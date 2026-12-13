//! `qz::build_program` over the from-source `e2e` cases (slice 2 plan section 7 Q: rows 97, 98, 49,
//! 99, 100; ticket ~MSXBHS6).
//!
//! Spec: quartzite 29.5.7 (from-source `e2e` case, decision N14-Q243), 29.5.1 (LI5, LI8, LI9), 29.5.5
//! (generated units, startup order N14-Q250, the unchecked list N14-Q252); lithos 14.4 IC-QZ. The
//! inputs are the files `source.toml` names; every expected value is the case's (`case.toml`,
//! `trace.txt`), a fact file's, or a rule's.

#![allow(clippy::doc_markdown)] // `LIR@1` and rule ids in prose

use std::path::PathBuf;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_emit::verify_image;
use quartzite_emu::Emu;
use quartzite_front::{Board, FactDb, File, FrontDefect, bind_board, compile_facts};
use quartzite_lir::{
    AccessClass, Init, InterpRun, LirMemory, LirTrace, LirUnit, RamMode, ScriptWorld, Symbol,
    TraceEnd, TraceEvent, interpret_in, print_trace, print_unit, verify_all,
};
use quartzite_mc::{McTable, thumb};
use quartzite_mid::{MidDefect, UNCHECKED_SLICE_2};
use quartzite_native::native_thumb;
use quartzite_obj::{Backend, annotation_to_json, obj_to_json};
use qz::{Built, ProgramFailure, ProgramInput, build_program};
use regolith_carry::{KindRegistry, PROFILE_V1};

// ---------------------------------------------------------------------------------------------
// The case and its build.

fn hex(s: &str) -> u64 {
    corpus::hex_u64(s).unwrap_or_else(|e| panic!("corpus: {e}"))
}

fn table() -> &'static McTable {
    thumb()
}

fn read(rel: &str) -> Vec<u8> {
    let p = corpus::repo_root().join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A from-source case: what `source.toml` names, read to bytes, and `case.toml`.
struct Case {
    name: String,
    dir: PathBuf,
    program: Symbol,
    sources: Vec<(String, Vec<u8>)>,
    carries: Vec<(String, Vec<u8>)>,
    facts: Vec<(String, Vec<u8>)>,
    toml: corpus::CaseToml,
}

fn files(list: &[String]) -> Vec<(String, Vec<u8>)> {
    list.iter().map(|p| (p.clone(), read(p))).collect()
}

fn case(name: &str) -> Case {
    let c = corpus::find(CaseKind::E2eSource, name)
        .unwrap_or_else(|| panic!("corpus: no from-source case e2e/{name}"));
    let st = corpus::read_source(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let case = corpus::read_case(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    Case {
        name: name.to_owned(),
        dir: c.path,
        program: Symbol::new(st.program.as_str()),
        sources: files(&st.sources),
        carries: files(&st.carries),
        facts: files(&st.facts),
        toml: case,
    }
}

fn refs(v: &[(String, Vec<u8>)]) -> Vec<File<'_>> {
    v.iter().map(|(p, b)| File { path: p, bytes: b }).collect()
}

/// `build_program` over the case, with the program text replaced by `source` when given.
fn build_with(
    c: &Case,
    source: Option<&str>,
    backend: &dyn Backend,
) -> Result<Built, ProgramFailure> {
    let mut sources = c.sources.clone();
    if let Some(s) = source {
        sources[0].1 = s.as_bytes().to_vec();
    }
    let s = refs(&sources);
    let k = refs(&c.carries);
    let f = refs(&c.facts);
    build_program(
        &ProgramInput {
            program: &c.program,
            sources: &s,
            carries: &k,
            facts: &f,
        },
        backend,
        table(),
    )
}

fn build(c: &Case) -> Built {
    build_with(c, None, &native_thumb())
        .unwrap_or_else(|f| panic!("e2e/{}: build_program failed: {f:?}", c.name))
}

fn source_text(c: &Case) -> String {
    String::from_utf8(c.sources[0].1.clone()).expect("UTF-8 source")
}

// ---------------------------------------------------------------------------------------------
// Runs (LI5, LI8, LI9), as `tests/build.rs` runs a hand-written case.

type Run = (Option<Symbol>, LirTrace);

fn world(script: &[String], waits: u64) -> ScriptWorld {
    ScriptWorld::new(script.iter().map(|s| hex(s)).collect(), Vec::new()).with_waits(waits)
}

/// The function at word `k` of the build's `vectors` item (29.5.7 `[[then]]` `vector`).
fn vector_fn(units: &[LirUnit], k: u64) -> Symbol {
    let v = units
        .iter()
        .flat_map(|u| u.data.iter())
        .find(|d| d.vectors)
        .expect("the build has a vectors item");
    match v.init.get(usize::try_from(k).expect("small")) {
        Some(Init::Addr { sym, offset: 0 }) => sym.clone(),
        other => panic!("vector word {k} names no function: {other:?}"),
    }
}

fn then_entry(row: &corpus::ThenRow, units: &[LirUnit]) -> Symbol {
    match (&row.entry, row.vector) {
        (Some(e), None) => Symbol::new(e.as_str()),
        (None, Some(k)) => vector_fn(units, k),
        _ => panic!("corpus: a [[then]] row has entry or vector"),
    }
}

/// Every run of the case on the interpreter, over the build's units and the link's address map
/// (29.5.7: "the interpreter runs on the link's own address map").
fn interp_runs(c: &Case, b: &Built) -> Vec<Run> {
    assert_eq!(
        c.toml.entry, "reset",
        "e2e/{}: a from-source case enters at reset",
        c.name
    );
    assert_eq!(c.toml.ram, "reset", "e2e/{}: ram = reset", c.name);
    let vb = verify_all(&b.units, &b.foreign)
        .unwrap_or_else(|r| panic!("e2e/{}: verify_all refused: {r:?}", c.name));
    let map = &b.linked.map;
    let mut mem = LirMemory::new(&vb, map, RamMode::Reset);
    let reset = vector_fn(&b.units, 1);
    let run = InterpRun {
        build: &vb,
        entry: &reset,
        args: &[],
        map,
        ram: RamMode::Reset,
        step_limit: c.toml.step_limit,
    };
    let first = interpret_in(&run, &mut mem, &mut world(&c.toml.script, c.toml.waits))
        .unwrap_or_else(|e| panic!("e2e/{}: interpret: {e:?}", c.name));
    let mut runs = vec![(None, first)];
    for row in &c.toml.then {
        let at = then_entry(row, &b.units);
        for _ in 0..row.times {
            let r = InterpRun { entry: &at, ..run };
            let t = interpret_in(&r, &mut mem, &mut world(&row.script, row.waits))
                .unwrap_or_else(|e| panic!("e2e/{}: interpret @{at}: {e:?}", c.name));
            runs.push((Some(at.clone()), t));
        }
    }
    runs
}

/// Every run of the case on the emulator over the image (LI5, LI9).
fn emu_runs(c: &Case, b: &Built) -> Vec<Run> {
    // The one space the units name: the RAM region's (every unit of a Thumb build from source
    // declares that space alone).
    let space = b
        .regions
        .regions
        .iter()
        .find(|r| r.name == b.regions.stack_region)
        .map(|r| r.space.clone())
        .expect("the stack region");
    let mut emu = Emu::new(&b.linked.image.elf, &b.linked.map)
        .unwrap_or_else(|e| panic!("e2e/{}: emu: {e:?}", c.name))
        .with_space(space);
    let first = emu
        .run_reset(&mut world(&c.toml.script, c.toml.waits), table())
        .unwrap_or_else(|e| panic!("e2e/{}: emu reset run: {e:?}", c.name));
    let mut runs = vec![(None, first)];
    for row in &c.toml.then {
        let sym = then_entry(row, &b.units);
        let at = match row.vector {
            Some(k) => u64::from(emu.vector(k)),
            None => b.linked.map.symbols[&sym],
        };
        for _ in 0..row.times {
            let t = emu
                .run_entry(at, &mut world(&row.script, row.waits), table())
                .unwrap_or_else(|e| panic!("e2e/{}: emu entry run @{sym}: {e:?}", c.name));
            runs.push((Some(sym.clone()), t));
        }
    }
    runs
}

fn print_runs(runs: &[Run]) -> String {
    let mut o = String::new();
    for (entry, t) in runs {
        if let Some(e) = entry {
            o.push_str("run @");
            o.push_str(e.as_str());
            o.push('\n');
        }
        o.push_str(&String::from_utf8_lossy(&print_trace(t)));
    }
    o
}

/// The checks every from-source case gets (29.5.7): stage 9 passes; `units[0]` is `startup`; the
/// first run ends `idle` (LI8); the interpreter and the emulator give equal traces from reset and at
/// each entry (LI5); `[map]` rows equal the link's; `unchecked` is the slice list (row 89).
fn check_built(c: &Case, b: &Built) -> Vec<Run> {
    verify_image(&b.linked.image.elf, &b.linked.annotation, table())
        .unwrap_or_else(|d| panic!("e2e/{}: stage 9: {d:?}", c.name));
    assert_eq!(
        b.units[0].name.as_str(),
        "startup",
        "e2e/{}: units[0]",
        c.name
    );
    assert_eq!(
        b.unchecked, UNCHECKED_SLICE_2,
        "e2e/{}: Built.unchecked",
        c.name
    );
    assert_eq!(
        (b.linked.map.stack.lo, b.linked.map.stack.hi),
        (hex(&c.toml.map.stack.0), hex(&c.toml.map.stack.1)),
        "e2e/{}: [map] stack",
        c.name
    );
    for (sym, addr) in &c.toml.map.symbols {
        assert_eq!(
            b.linked.map.symbols.get(&Symbol::new(sym.as_str())),
            Some(&hex(addr)),
            "e2e/{}: [map] symbol {sym}",
            c.name
        );
    }
    assert!(
        c.toml.map.extents.is_empty(),
        "e2e/{}: [map] extents of a from-source case are not compared here",
        c.name
    );
    let it = interp_runs(c, b);
    assert_eq!(
        it[0].1.end,
        TraceEnd::Idle,
        "e2e/{}: the reset run ends idle (LI8)",
        c.name
    );
    let et = emu_runs(c, b);
    assert_eq!(it.len(), et.len());
    for (k, ((e, a), (_, z))) in it.iter().zip(&et).enumerate() {
        assert_eq!(
            a, z,
            "e2e/{}: run {k} (@{e:?}): interpreter against emulator (LI5)",
            c.name
        );
    }
    it
}

/// The bytes a build gives: printed units, `Obj@1` of each, image, annotation.
#[derive(Debug, PartialEq, Eq)]
struct BuildBytes {
    lir: Vec<Vec<u8>>,
    objs: Vec<Vec<u8>>,
    elf: Vec<u8>,
    ann: Vec<u8>,
}

fn bytes_of(b: &Built) -> BuildBytes {
    let vb = verify_all(&b.units, &b.foreign).expect("verified");
    let be = native_thumb();
    BuildBytes {
        lir: b.units.iter().map(print_unit).collect(),
        objs: b
            .units
            .iter()
            .map(|u| obj_to_json(&be.lower(&vb, u, table()).expect("lowers")))
            .collect(),
        elf: b.linked.image.elf.clone(),
        ann: annotation_to_json(&b.linked.annotation),
    }
}

fn double_run(c: &Case) {
    let a = bytes_of(&build(c));
    let z = bytes_of(&build(c));
    assert_eq!(a.lir, z.lir, "e2e/{}: LIR@1 text of two builds", c.name);
    assert_eq!(a.objs, z.objs, "e2e/{}: Obj@1 of two builds", c.name);
    assert!(a.elf == z.elf, "e2e/{}: image bytes of two builds", c.name);
    assert_eq!(a.ann, z.ann, "e2e/{}: annotation of two builds", c.name);
}

/// The accepted trace of a case (29.5.7): `trace.txt` once review accepted it.
fn assert_trace(c: &Case, runs: &[Run]) {
    let want = corpus::read_trace(&c.dir).unwrap_or_default();
    let got = print_runs(runs);
    if got.as_bytes() != want.as_slice() {
        let out = std::env::temp_dir().join(format!("qz_source_{}_trace.txt", c.name));
        std::fs::write(&out, &got).expect("write the trace for review");
        panic!(
            "e2e/{}: the trace differs from trace.txt (or there is none); this run's trace is at {}",
            c.name,
            out.display()
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Row 97.

/// Row 97: the baseline image of 20.0 (`use`, `policy`, `runtime { stack, init, vectors, idle,
/// panic }`, `let cause`, no context) builds from source, passes stage 9, runs equal on the
/// interpreter and the emulator, and two builds are byte equal. No context: no `tim6`, `iwdg`,
/// `pendsv` vector is bound, and the ledger line names no service.
#[test]
fn the_baseline_program_builds_to_a_verified_image() {
    let c = case("baseline");
    let b = build(&c);
    let runs = check_built(&c, &b);
    let names: Vec<&str> = b.units.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(
        names,
        ["startup", "rt.boot", "rt.panic"],
        "unit order of 29.5.5"
    );
    assert!(c.toml.then.is_empty());
    let v = b
        .units
        .iter()
        .flat_map(|u| u.data.iter())
        .find(|d| d.vectors)
        .expect("vectors");
    let bound: Vec<usize> = v
        .init
        .iter()
        .enumerate()
        .filter(|(_, i)| matches!(i, Init::Addr { .. }))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(bound, [0, 1], "the stack word and the reset slot alone");
    assert_eq!(b.regions.arch.as_str(), "thumbv7em");
    assert_inside_ledger(&c, &b, &runs);
    double_run(&c);
    assert_trace(&c, &runs);
}

/// Row 97, `cache:` (20.4, decision N14-Q259): on a part with a cache the entry is required, so the
/// baseline without it is `Q34401 runtime_entry_missing` naming `cache`, at stage 3.
#[test]
fn the_baseline_without_a_cache_entry_is_q34401() {
    let c = case("baseline");
    let src = source_text(&c);
    let line = src
        .lines()
        .find(|l| l.trim_start().starts_with("cache:"))
        .expect("the baseline writes `cache:`");
    let without = src.replacen(&format!("{line}\n"), "", 1);
    match build_with(&c, Some(&without), &native_thumb()) {
        Err(ProgramFailure::User(ds)) => {
            assert_eq!(ds.len(), 1, "{ds:#?}");
            assert_eq!(ds[0].code().to_string(), "Q34401", "{ds:#?}");
            let d = format!("{:?}", ds[0]);
            assert!(d.contains(r#"("entry", "cache")"#), "{d}");
        }
        other => panic!("want Q34401, got {:?}", other.map(|b| b.ledger_line)),
    }
}

/// Row 97, region table (29.5.7, decision N14-Q260): the stack's region is offered whole, the stack
/// fixed at the range `runtime { stack: }` states, so the RAM above the stack is not dropped.
#[test]
fn the_region_table_offers_the_stack_region_whole() {
    let c = case("baseline");
    let b = build(&c);
    let (facts, _) = facts_and_board(&c);
    let sram1 = facts.region(&Symbol::new("sram1")).expect("sram1");
    let row = b
        .regions
        .regions
        .iter()
        .find(|r| r.name.as_str() == "sram1")
        .expect("a sram1 row");
    assert_eq!((row.lo, row.hi), (sram1.lo, sram1.hi));
    assert_eq!(b.regions.stack_top, Some(hex(&c.toml.map.stack.1)));
    assert_eq!(
        b.regions.stack_size,
        hex(&c.toml.map.stack.1) - hex(&c.toml.map.stack.0)
    );
}

// ---------------------------------------------------------------------------------------------
// Row 98.

fn assert_front_unsupported(got: Result<Built, ProgramFailure>, what: &str) -> String {
    match got {
        Err(ProgramFailure::Front(FrontDefect::Unsupported(n))) => n,
        Err(other) => panic!("{what}: want Front(Unsupported), got {other:?}"),
        Ok(_) => panic!("{what}: built"),
    }
}

/// Row 98 (slice 2 plan section 4, rule 1, at the seam): a construct outside the subset is a tool
/// defect naming it, from stages 0 to 2 (`ProgramFailure::Front`) and from stages 3 to 6
/// (`ProgramFailure::Mid`), never a `User` diagnostic. Front: each refused-form source of
/// `_toolchain/src/unsupported/`, put in Blinky's place, and a second carry. Mid: a `run` period
/// that is no whole number of tick periods (29.5.5, until `time.tick_tolerance` is read).
#[test]
fn a_front_or_mid_unsupported_is_a_tool_defect_never_a_user_diagnostic() {
    let c = case("blinky");
    let dir = corpus::root().join("src/unsupported");
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("src/unsupported")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "qz"))
        .collect();
    names.sort();
    assert!(!names.is_empty(), "corpus: no refused-form source");
    for path in &names {
        let text = std::fs::read_to_string(path).expect("a source");
        let form = path.file_stem().and_then(|x| x.to_str()).expect("a name");
        let refused = assert_front_unsupported(
            build_with(&c, Some(&text), &native_thumb()),
            &format!("src/unsupported/{form}.qz"),
        );
        // The file is named `<class>_<form>` (WP-D); the defect names the form.
        let (_, want) = form.split_once('_').expect("<class>_<form>");
        assert_eq!(refused, want, "{form}: the defect names the form");
    }

    // Two carries: the slice reads one.
    let two = [c.carries[0].clone(), c.carries[0].clone()];
    let carries = refs(&two);
    let sources = refs(&c.sources);
    let facts = refs(&c.facts);
    let got = build_program(
        &ProgramInput {
            program: &c.program,
            sources: &sources,
            carries: &carries,
            facts: &facts,
        },
        &native_thumb(),
        table(),
    );
    assert!(assert_front_unsupported(got, "two carries").contains("carries"));

    // Stages 3 to 6: 500.5 ms is no whole number of 1 ms ticks.
    let src = source_text(&c);
    assert!(src.contains("every 500ms"));
    let odd = src.replace("every 500ms", "every 500500us");
    match build_with(&c, Some(&odd), &native_thumb()) {
        Err(ProgramFailure::Mid(MidDefect::Unsupported(n))) => {
            assert!(n.contains("whole number of tick periods"), "{n}");
        }
        other => panic!(
            "a period of 500.5 ms: want Mid(Unsupported), got {:?}",
            other.map(|b| b.ledger_line)
        ),
    }
}

// ---------------------------------------------------------------------------------------------
// Row 49.

/// Row 49: Blinky builds from source to an image that passes stage 9; on the interpreter and the
/// emulator the reset run and every entry run of `case.toml` (two rounds of 500 tick entries and
/// one dispatch entry) give equal traces (LI5, LI9); two builds are byte equal. Unit order, ledger
/// line and unchecked list are those of 29.5.5 and G.0c.
#[test]
fn blinky_builds_to_a_verified_image() {
    let c = case("blinky");
    let b = build(&c);
    let _ = check_built(&c, &b);
    let names: Vec<&str> = b.units.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "startup",
            "rt.boot",
            "rt.expiry",
            "rt.tick",
            "rt.dispatch.0",
            "ctx.blink",
            "rt.panic"
        ],
        "unit order of 29.5.5"
    );
    assert_eq!(
        b.ledger_line,
        "runtime: tick, 1 level, monitor, supervision"
    );
    double_run(&c);
}

// ---------------------------------------------------------------------------------------------
// Row 99.

/// The MMIO stores of a run, as `(addr, value)`.
fn mmio_stores(t: &LirTrace) -> Vec<(u64, u64)> {
    t.events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access {
                class: AccessClass::Mmio1,
                store: true,
                addr,
                value,
                ..
            } => Some((*addr, *value)),
            _ => None,
        })
        .collect()
}

/// The compiled facts and the bound board of a case (stage 0 alone, to read expected addresses).
fn facts_and_board(c: &Case) -> (FactDb, Board) {
    let f = refs(&c.facts);
    let facts = compile_facts(&f).expect("the facts compile");
    let carry = regolith_carry::parse(&c.carries[0].1, KindRegistry::builtin(), &[PROFILE_V1])
        .expect("the carry is accepted");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("the board binds");
    (facts, board)
}

/// Row 99: on the emulator, the LED's pin is driven only by the dispatch entry that follows each
/// 500th tick entry: first the `set`, then the `clear` sequence of its port (GPIO_V2 `BSRR`, bit
/// `b` and bit `b + 16`, from the fact file); no tick entry touches the port. Every MMIO access of
/// every run lies in a `Built.taken` extent, `pwr` and `flash_if` included (N14-Q258).
#[test]
fn blinky_drives_the_led_once_per_500_ticks_and_touches_nothing_outside_its_ledger() {
    let c = case("blinky");
    let b = build(&c);
    let (facts, board) = facts_and_board(&c);
    let pin = board.pin(&Symbol::new("led")).expect("led").clone();
    let port = facts.peripheral(&pin.port).expect("the port row");
    let bsrr = port.base
        + facts
            .register(&port.block, &Symbol::new("BSRR"))
            .expect("BSRR")
            .offset;
    assert!(
        b.taken
            .iter()
            .any(|(r, lo, hi)| r == &pin.port && (*lo, *hi) == port.extent),
        "the LED's port is taken with its extent"
    );

    let runs = emu_runs(&c, &b);
    // runs: 0 reset, 1..=500 tick, 501 dispatch, 502..=1001 tick, 1002 dispatch.
    for (k, (e, _)) in runs.iter().enumerate() {
        let want = match k {
            0 => None,
            501 | 1002 => Some("rt.dispatch.0.isr"),
            _ => Some("rt.tick.isr"),
        };
        assert_eq!(e.as_ref().map(Symbol::as_str), want, "run {k}");
    }
    let led: Vec<(usize, Vec<(u64, u64)>)> = runs
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, (_, t))| {
            let s = mmio_stores(t)
                .into_iter()
                .filter(|&(a, _)| (port.extent.0..port.extent.1).contains(&a))
                .collect::<Vec<_>>();
            (k, s)
        })
        .filter(|(_, s)| !s.is_empty())
        .collect();
    let bit = u32::from(pin.bit);
    assert_eq!(
        led,
        vec![
            (501, vec![(bsrr, 1 << bit)]),
            (1002, vec![(bsrr, 1 << (bit + 16))])
        ],
        "the LED is set at the first dispatch entry and cleared at the second"
    );

    assert_inside_ledger(&c, &b, &runs);
}

/// Every access of every run lies in a `Built.taken` extent (20.0 Rule T, `Q84420
/// runtime_ledger_escape`): the clock floor item takes the blocks its `apply` sequences and their
/// gates write (N14-Q258), so the reset run touches no untaken block. A dynamic check over the runs
/// of the case; `ledger_escape` stays on the unchecked list until stage 8 runs it on the image.
fn assert_inside_ledger(c: &Case, b: &Built, runs: &[Run]) {
    let in_taken = |a: u64| b.taken.iter().any(|&(_, lo, hi)| lo <= a && a < hi);
    for (k, (_, t)) in runs.iter().enumerate() {
        for ev in &t.events {
            if let TraceEvent::Access { addr, .. } = ev {
                assert!(
                    in_taken(*addr),
                    "e2e/{}: run {k}: access at {addr:#010x} outside every taken extent",
                    c.name
                );
            }
        }
    }
    assert!(b.unchecked.contains(&"ledger_escape"));
}

// ---------------------------------------------------------------------------------------------
// Row 100.

/// Row 100: the trace of Blinky equals `trace.txt`, accepted by review once rows 49 and 99 passed
/// (29.5.7; N14-Q250). What review checked is the comment at the head of `e2e/blinky/case.toml`.
#[test]
fn blinky_trace_equals_the_accepted_trace() {
    let c = case("blinky");
    let b = build(&c);
    let runs = interp_runs(&c, &b);
    assert_trace(&c, &runs);
}
