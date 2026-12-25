//! `qz::build_program` over the from-source `e2e` cases (slice 2 plan section 7 Q: rows 97, 98, 49,
//! 99, 100; ticket ~MSXBHS6).
//!
//! Spec: quartzite 29.5.7 (from-source `e2e` case, decision N14-Q243), 29.5.1 (LI5, LI8, LI9), 29.5.5
//! (generated units, startup order N14-Q250, the unchecked list N14-Q252); lithos 14.4 IC-QZ. The
//! inputs are the files `source.toml` names; every expected value is the case's (`case.toml`,
//! `trace.txt`), a fact file's, or a rule's.

#![allow(clippy::doc_markdown)] // `LIR@1` and rule ids in prose

use std::fmt::Write;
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
    // Ticket C6 (L571): NMI and HardFault (words 2 and 3) are bound to the panic entry.
    assert_eq!(
        bound,
        [0, 1, 2, 3],
        "the stack word, the reset slot, and the NMI and HardFault traps"
    );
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

/// The form a front refusal names: a source construct is located with its file, line and column
/// (decision N14-L417); an input count is not.
fn assert_front_unsupported(got: Result<Built, ProgramFailure>, what: &str) -> String {
    match got {
        Err(ProgramFailure::Front(FrontDefect::Unsupported(n))) => n,
        Err(ProgramFailure::Front(FrontDefect::UnsupportedAt(r))) => {
            assert!(r.span.line > 0 && r.span.col > 0, "{what}: {r}");
            assert!(!r.what.is_empty(), "{what}: a refusal says what it refuses");
            r.form
        }
        // an item the front reads and carries unbuilt is refused by the mid stage (~4JFPNC2)
        Err(ProgramFailure::Mid(MidDefect::UnsupportedAt(r))) if what.contains("unsupported/") => {
            assert!(r.span.line > 0 && r.span.col > 0, "{what}: {r}");
            r.form
        }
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
        // Located at the run line since N14-L428 (slice 3 WP-G).
        Err(ProgramFailure::Mid(MidDefect::UnsupportedAt(r))) => {
            assert!(r.what.contains("whole number of tick periods"), "{r}");
            assert!(
                odd.lines()
                    .nth(r.span.line as usize - 1)
                    .is_some_and(|l| l.starts_with("run ")),
                "{r}"
            );
        }
        other => panic!(
            "a period of 500.5 ms: want Mid(UnsupportedAt), got {:?}",
            other.map(|b| b.ledger_line)
        ),
    }
}

// ---------------------------------------------------------------------------------------------
// Row 49.

/// A task that takes a `&ResetCause` parameter bound to the reset-cause `let` builds (N14-L455):
/// no body form reads a cause, so the report says it is not latched.
#[test]
fn a_task_with_a_reset_cause_parameter_builds_and_reports_the_cause_not_latched() {
    let c = case("blinky");
    let text = source_text(&c)
        .replace(
            "task blink(led: Pin[Output])",
            "task blink(led: Pin[Output], why: &ResetCause)",
        )
        .replace("run blink(board.led)", "run blink(board.led, &cause)");
    match build_with(&c, Some(&text), &native_thumb()) {
        Ok(b) => assert!(
            b.ledger_line
                .contains("reset cause: not latched (bound, never read)"),
            "{}",
            b.ledger_line
        ),
        other => panic!("want a build, got {:?}", other.map(|b| b.ledger_line)),
    }
}

/// Row 49: Blinky builds from source to an image that passes stage 9; on the interpreter and the
/// emulator the reset run and every entry run of `case.toml` (two rounds of 500 tick entries and
/// one dispatch entry) give equal traces (LI5, LI9); two builds are byte equal. Unit order, ledger
/// line and unchecked list are those of 29.5.5 and G.0c.
/// The files of one member share one scope (decision N14-L443): Blinky cut before its first
/// `task` builds the image of the one file, in either path order.
#[test]
fn a_two_file_blinky_builds_the_same_image() {
    let c = case("blinky");
    let one = build(&c);
    let text = source_text(&c);
    let at = text.find("\ntask ").expect("a task") + 1;
    let (head, tail) = text.split_at(at);
    let path = c.sources[0].0.clone();
    for other in ["a_tasks.qz", "z_tasks.qz"] {
        let mut split = vec![
            (path.clone(), head.as_bytes().to_vec()),
            (other.to_owned(), tail.as_bytes().to_vec()),
        ];
        split.sort();
        let (s, k, f) = (refs(&split), refs(&c.carries), refs(&c.facts));
        let two = build_program(
            &ProgramInput {
                program: &c.program,
                sources: &s,
                carries: &k,
                facts: &f,
            },
            &native_thumb(),
            table(),
        )
        .unwrap_or_else(|e| panic!("{other}: {e}"));
        assert_eq!(two.linked.image.elf, one.linked.image.elf, "{other}");
    }
}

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

// ---------------------------------------------------------------------------------------------
// Timer and watchdog register models (ticket ~NE3CGSC).
//
// The emulator models no peripheral: an MMIO load reads the case's script, a store changes nothing
// (quartzite-emu, LI5), so the accepted trace alone cannot show that a configured period takes
// effect. These worlds answer the loads and stores of the timer and watchdog blocks with the
// register behaviour of the vendor text; every address and bit position is read from the facts.
// Loads of any other block read the case script's two values in turn.

/// The bit of field `f` of register `r` of `block`.
fn bit_of(facts: &FactDb, block: &Symbol, r: &str, f: &str) -> u64 {
    let reg = facts
        .register(block, &Symbol::new(r))
        .unwrap_or_else(|| panic!("{block}.{r}"));
    let fld = reg
        .fields
        .iter()
        .find(|x| x.name.as_str() == f)
        .unwrap_or_else(|| panic!("{block}.{r}.{f}"));
    1 << fld.lo
}

fn addr_of(facts: &FactDb, periph: &str, r: &str) -> u64 {
    let p = facts
        .peripheral(&Symbol::new(periph))
        .expect("a peripheral row");
    p.base
        + facts
            .register(&p.block, &Symbol::new(r))
            .unwrap_or_else(|| panic!("{}.{r}", p.block))
            .offset
}

/// One TIM_BASIC instance, ST RM0440 Rev 9 32.3.4 ("PSC .. is buffered. The new prescaler ratio is
/// taken into account at the next update event"), 32.3.5 (UG generates an update event; with URS
/// set "the UIF flag is not set"; UDIS set: no update, "shadow registers keep their value"), 32.4.4
/// (UIF `rc_w0`), 32.4.5 (UG), 32.4.7 (PSC "loaded into the active prescaler register at each update
/// event"). ARPE is clear in every sequence, so ARR is not modelled. Reset values 0 (32.4).
struct TimModel {
    at: [u64; 6], // CR1, DIER, SR, EGR, PSC, CNT
    cen: u64,
    udis: u64,
    urs: u64,
    uie: u64,
    uif: u64,
    ug: u64,
    cr1: u64,
    dier: u64,
    sr: u64,
    psc: u64,
    active_psc: u64,
    /// `(PSC, active prescaler)` at each write that sets CEN from clear.
    starts: Vec<(u64, u64)>,
}

impl TimModel {
    fn new(facts: &FactDb, periph: &str) -> TimModel {
        let block = facts
            .peripheral(&Symbol::new(periph))
            .expect("row")
            .block
            .clone();
        assert_eq!(block.as_str(), "TIM_BASIC", "{periph}");
        let a = |r| addr_of(facts, periph, r);
        let b = |r, f| bit_of(facts, &block, r, f);
        TimModel {
            at: [a("CR1"), a("DIER"), a("SR"), a("EGR"), a("PSC"), a("CNT")],
            cen: b("CR1", "CEN"),
            udis: b("CR1", "UDIS"),
            urs: b("CR1", "URS"),
            uie: b("DIER", "UIE"),
            uif: b("SR", "UIF"),
            ug: b("EGR", "UG"),
            cr1: 0,
            dier: 0,
            sr: 0,
            psc: 0,
            active_psc: 0,
            starts: Vec::new(),
        }
    }

    fn load(&self, addr: u64) -> Option<u64> {
        let [cr1, dier, sr, egr, psc, cnt] = self.at;
        Some(match addr {
            a if a == cr1 => self.cr1,
            a if a == dier => self.dier,
            a if a == sr => self.sr,
            a if a == psc => self.psc,
            a if a == egr || a == cnt => 0,
            _ => return None,
        })
    }

    fn store(&mut self, addr: u64, v: u64) -> bool {
        let [cr1, dier, sr, egr, psc, cnt] = self.at;
        match addr {
            a if a == cr1 => {
                if self.cr1 & self.cen == 0 && v & self.cen != 0 {
                    self.starts.push((self.psc, self.active_psc));
                }
                self.cr1 = v;
            }
            a if a == dier => self.dier = v,
            a if a == sr => self.sr &= v,
            a if a == psc => self.psc = v,
            a if a == egr => {
                if v & self.ug != 0 && self.cr1 & self.udis == 0 {
                    self.active_psc = self.psc;
                    if self.cr1 & self.urs == 0 {
                        self.sr |= self.uif;
                    }
                }
            }
            a if a == cnt => {}
            _ => return false,
        }
        true
    }

    /// An update interrupt is requested: UIF and UIE both set (32.4.3, 32.4.4).
    fn pending(&self) -> bool {
        self.sr & self.uif != 0 && self.dier & self.uie != 0
    }
}

/// The IWDG_V1 instance, ST RM0440 Rev 9 35.3.2 (window option disabled: write PR and RLR, "5. Wait
/// for the registers to be updated (IWDG_SR = 0x0000 0000)", then "6. Refresh the counter value with
/// IWDG_RLR"), 35.4.4 (PVU and RVU are set while an update "is ongoing", up to five cycles; a value
/// can be changed only once its bit is clear). The model keeps a bit set for the first SR read after
/// the write and clears it after that read: the update is still ongoing right after the write.
struct IwdgModel {
    kr: u64,
    pr: u64,
    rlr: u64,
    sr: u64,
    pvu: u64,
    rvu: u64,
    ongoing: u64,
    /// The SR bits still ongoing at each 0xAAAA write that follows a PR or RLR write.
    refreshes: Vec<u64>,
    configured: bool,
}

impl IwdgModel {
    fn new(facts: &FactDb, periph: &str) -> IwdgModel {
        let block = facts
            .peripheral(&Symbol::new(periph))
            .expect("row")
            .block
            .clone();
        assert_eq!(block.as_str(), "IWDG_V1", "{periph}");
        IwdgModel {
            kr: addr_of(facts, periph, "KR"),
            pr: addr_of(facts, periph, "PR"),
            rlr: addr_of(facts, periph, "RLR"),
            sr: addr_of(facts, periph, "SR"),
            pvu: bit_of(facts, &block, "SR", "PVU"),
            rvu: bit_of(facts, &block, "SR", "RVU"),
            ongoing: 0,
            refreshes: Vec::new(),
            configured: false,
        }
    }

    fn load(&mut self, addr: u64) -> Option<u64> {
        if addr == self.sr {
            let v = self.ongoing;
            self.ongoing = 0;
            return Some(v);
        }
        (addr == self.pr || addr == self.rlr || addr == self.kr).then_some(0)
    }

    fn store(&mut self, addr: u64, v: u64) -> bool {
        if addr == self.pr {
            self.ongoing |= self.pvu;
            self.configured = true;
        } else if addr == self.rlr {
            self.ongoing |= self.rvu;
            self.configured = true;
        } else if addr == self.kr {
            if v & 0xffff == 0xaaaa && self.configured {
                self.refreshes.push(self.ongoing);
            }
        } else {
            return false;
        }
        true
    }
}

/// The timer and watchdog models, and the case script's two values for every other load.
struct HwWorld {
    tims: Vec<TimModel>,
    iwdg: IwdgModel,
    other: [u64; 2],
    next: usize,
}

impl quartzite_lir::InterpWorld for HwWorld {
    fn load(&mut self, _space: &Symbol, addr: u64, _width: u8) -> Option<u64> {
        if let Some(v) = self.tims.iter().find_map(|t| t.load(addr)) {
            return Some(v);
        }
        if let Some(v) = self.iwdg.load(addr) {
            return Some(v);
        }
        let v = self.other[self.next % 2];
        self.next += 1;
        Some(v)
    }

    fn store(&mut self, _space: &Symbol, addr: u64, _width: u8, value: u64) {
        if !self.tims.iter_mut().any(|t| t.store(addr, value)) {
            let _ = self.iwdg.store(addr, value);
        }
    }

    fn foreign(
        &mut self,
        _sym: &Symbol,
        _args: &[quartzite_lir::LirValue],
    ) -> Option<quartzite_lir::ForeignCall> {
        None
    }

    fn wait(&mut self) -> bool {
        false
    }
}

/// Blinky's reset run, 500 tick entries and one dispatch entry on the emulator, with the tick timer
/// (`tim6`), the budget timer (`tim7`) and the watchdog (`iwdg`) answered by the register models:
/// - each timer counts with the prescaler its sequence wrote when its counter is enabled: the
///   tick's `start_periodic` must load PSC into the active prescaler by an update event (EGR.UG)
///   before CEN, else the first period runs at the reset prescaler (ST RM0440 Rev 9 32.3.4);
/// - that update event leaves no update interrupt pending at the end of startup (URS, or UIF
///   cleared, 32.3.5), else the first tick entry comes at once;
/// - the watchdog's refresh after PR and RLR comes once neither update is ongoing (35.3.2 step 5).
#[test]
fn blinky_timers_start_with_their_prescaler_loaded_and_no_update_pending() {
    let c = case("blinky");
    let b = build(&c);
    let (facts, _) = facts_and_board(&c);
    let src = source_text(&c);
    assert!(src.contains("periodic(board.tim6") && src.contains("budget_timer: board.tim7"));
    let other = [hex(&c.toml.script[0]), hex(&c.toml.script[1])];
    let mut w = HwWorld {
        tims: vec![TimModel::new(&facts, "tim6"), TimModel::new(&facts, "tim7")],
        iwdg: IwdgModel::new(&facts, "iwdg"),
        other,
        next: 0,
    };
    let space = b
        .regions
        .regions
        .iter()
        .find(|r| r.name == b.regions.stack_region)
        .map(|r| r.space.clone())
        .expect("the stack region");
    let mut emu = Emu::new(&b.linked.image.elf, &b.linked.map)
        .expect("emu")
        .with_space(space);
    let t = emu.run_reset(&mut w, table()).expect("reset run");
    assert_eq!(t.end, TraceEnd::Idle, "the reset run ends at the idle wait");

    let tick = &w.tims[0];
    assert_eq!(tick.starts.len(), 1, "the tick timer is started once");
    let (psc, active) = tick.starts[0];
    assert_ne!(psc, 0, "Blinky's tick divides the timer clock (PSC 3)");
    assert_eq!(
        active, psc,
        "tim6 counts with the prescaler start_periodic wrote (no update event loaded it)"
    );
    assert!(
        !tick.pending(),
        "no tick interrupt is pending at the end of startup (the update event set UIF)"
    );
    assert!(!w.iwdg.refreshes.is_empty(), "the watchdog is started");
    assert!(
        w.iwdg.refreshes.iter().all(|&o| o == 0),
        "the watchdog refresh waits for PVU and RVU: ongoing at each refresh {:?}",
        w.iwdg.refreshes
    );

    // As case.toml: 500 tick entries (the 500th pends the dispatch level), then one dispatch entry.
    for k in std::iter::repeat_n(70, 500).chain([14]) {
        let at = u64::from(emu.vector(k));
        let t = emu.run_entry(at, &mut w, table()).expect("entry run");
        assert_eq!(t.end, TraceEnd::Ret(None), "vector {k}: the entry returns");
    }
    let budget = &w.tims[1];
    assert!(!budget.starts.is_empty(), "the dispatch entry arms tim7");
    for &(psc, active) in &budget.starts {
        assert_eq!(active, psc, "tim7 counts with the prescaler its PSC holds");
    }
}

// ---------------------------------------------------------------------------------------------
// Numeric task bodies (ESC wave W4).

/// The LED writes of one run: `true` for the on word of the pin, `false` for the off word.
fn led_writes(trace: &LirTrace) -> Vec<bool> {
    trace
        .events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access {
                class: AccessClass::Mmio1,
                store: true,
                value,
                ..
            } => match value {
                0x20 => Some(true),
                0x20_0000 => Some(false),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// `body` in place of blinky's task, built and run on the interpreter and the emulator: the two
/// agree, and the LED writes of the two dispatch entries are `first` and `second`.
fn numeric_task(body: &str, first: &[bool], second: &[bool]) {
    let c = case("blinky");
    let old = "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }";
    let src = source_text(&c);
    assert!(src.contains(old));
    let task = format!("task blink(led: Pin[Output]) {{\n{body}\n}}");
    let b = build_with(&c, Some(&src.replace(old, &task)), &native_thumb())
        .unwrap_or_else(|f| panic!("the numeric task builds: {f:?}"));
    let it = interp_runs(&c, &b);
    let et = emu_runs(&c, &b);
    assert_eq!(it, et, "interpreter against emulator (LI5)");
    let dispatch = vector_fn(&b.units, 14);
    let got: Vec<Vec<bool>> = it
        .iter()
        .filter(|(e, _)| e.as_ref() == Some(&dispatch))
        .map(|(_, t)| led_writes(t))
        .collect();
    assert_eq!(got.len(), 2, "two dispatch entries");
    assert_eq!(got[0], first, "first release");
    assert_eq!(got[1], second, "second release");
}

/// Exact integer `+ - *`, the comparisons and a `let`.
#[test]
fn integer_arithmetic_and_comparisons_run_to_the_stated_values() {
    let t = vec![true, true, false, true, true];
    numeric_task(
        "    let a: i16 = 100;
    let b: i16 = -7;
    led.set(a * b < 0);
    led.set(a + b == 93);
    led.set(a - b >= 108);
    led.set(a > b);
    led.set(a != b);",
        &t,
        &t,
    );
}

/// The four rounding words, ties away from zero and toward negative on `.floor`.
#[test]
fn rounding_words_run_to_the_stated_values() {
    let t = vec![true; 5];
    numeric_task(
        "    let h: fixed<i16, frac: 8> = 0.5;
    let nh = 0 - h;
    led.set(h.to(i16, .round) == 1);
    led.set(nh.to(i16, .round) == -1);
    led.set(nh.to(i16, .floor) == -1);
    led.set(nh.to(i16, .ceil) == 0);
    led.set(nh.to(i16, .trunc) == 0);",
        &t,
        &t,
    );
}

/// A `fixed` product at the sum of its scales, then back to one scale, and the range words.
#[test]
fn fixed_products_and_range_words_run_to_the_stated_values() {
    let t = vec![true; 5];
    numeric_task(
        "    let x: fixed<i16, frac: 8> = 1.5;
    let y: fixed<i16, frac: 8> = 2.25;
    let p = x * y;
    led.set(p.to(fixed<i16, frac: 8>, .round, .sat) == 3.375);
    let big: i16 = 300;
    let ng: i16 = -300;
    led.set(big.to(i8, .sat) == 127);
    led.set(ng.to(i8, .sat) == -128);
    led.set(big.to(i8, .wrap) == 44);
    led.set(ng.to(i8, .wrap) == -44);",
        &t,
        &t,
    );
}

/// An `if` with an `else` and a nested `if`, and a `state` that persists between releases.
#[test]
fn branches_and_a_persistent_state_run_to_the_stated_values() {
    numeric_task(
        "    static n: i16 = 0;
    let a: i16 = 100;
    let b: i16 = -7;
    if a > b {
        let d = a - b;
        if d == 107 { led.set(true); } else { led.set(false); }
    } else {
        led.set(false);
    }
    n = (n + 1).to(i16, .wrap);
    led.set(n == 1);",
        &[true, true],
        &[true, false],
    );
}

/// A body of sixty `led.set` lines is far past one `ldr_pc` reach (1020 bytes) from its first use:
/// the literal pool is placed in islands inside the function, and both engines still agree.
#[test]
fn a_long_body_runs_past_one_literal_pool_reach() {
    let mut body = String::from("    let a: i16 = 100;\n");
    let mut want = Vec::new();
    for k in 0..60i16 {
        let on = k % 3 != 0;
        let cmp = if on { ">" } else { "<" };
        writeln!(body, "    led.set(a {cmp} {});", 50 + k % 2).expect("a write to a String");
        want.push(on);
    }
    numeric_task(&body, &want, &want);
}

/// `/_ /^ /~` and `%` over integers: floor, ceiling and nearest (ties away from zero) of negative
/// and positive dividends, by a literal and by a runtime divisor, and the floor modulo of either
/// sign. The values are the hand-stated ones; the interpreter and the emulator agree on them.
#[test]
fn integer_division_and_modulo_run_to_the_stated_values() {
    let t = vec![true; 24];
    numeric_task(
        "    static k: u8 = 4;
    let n: i16 = -7;
    let p: i16 = 7;
    let m = k + 1;
    led.set(n /_ 2 == -4);
    led.set(n /^ 2 == -3);
    led.set(n /~ 2 == -4);
    led.set(p /_ 2 == 3);
    led.set(p /^ 2 == 4);
    led.set(p /~ 2 == 4);
    led.set(n /~ 3 == -2);
    let q: i16 = -8;
    led.set(q /~ 3 == -3);
    led.set(n /_ m == -2);
    led.set(n /^ m == -1);
    led.set(n /~ m == -1);
    led.set(p /_ m == 1);
    led.set(p /^ m == 2);
    led.set(p /~ m == 1);
    led.set(n % 3 == 2);
    led.set(p % 3 == 1);
    led.set(n % m == 3);
    led.set(p % m == 2);
    led.set(p % -3 == -2);
    led.set(n % -3 == -1);
    led.set(n /_ -2 == 3);
    led.set(n /^ -2 == 4);
    led.set(p /_ -2 == -4);
    led.set(p /~ -2 == -4);",
        &t,
        &t,
    );
}

/// A fixed dividend over a fixed literal keeps its scale: `(x << 1) / 3` at 2^-8.
#[test]
fn fixed_division_runs_to_the_stated_values() {
    let t = vec![true; 3];
    numeric_task(
        "    let x: fixed<i16, frac: 8> = 1.0;
    let d = 1.5;
    led.set(x /_ d == 0.6640625);
    led.set(x /^ d == 0.66796875);
    led.set(x /~ d == 0.66796875);",
        &t,
        &t,
    );
}

/// `m / 2^f` as an exact decimal literal.
fn dyadic(m: i64, f: u32) -> String {
    let scaled = i128::from(m.unsigned_abs()) * 5i128.pow(f);
    let digits = format!("{scaled:0>width$}", width = f as usize + 1);
    let (whole, frac) = digits.split_at(digits.len() - f as usize);
    let sign = if m < 0 { "-" } else { "" };
    if f == 0 {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{frac}")
    }
}

/// `sin` and `cos` of a `rot2<u16>` angle run to the reference model's values, to the bit, on the
/// interpreter and the emulator (the model's 2 LSB bound is checked over all 65536 angles in
/// quartzite-mid).
#[test]
fn sin_and_cos_run_to_the_reference_models_values() {
    use quartzite_mid::body::model::{cos_q15, sin_q15};
    let angles: [u16; 14] = [
        0, 1, 4095, 8192, 10_000, 16_383, 16_384, 20_000, 32_768, 40_000, 49_152, 50_000, 60_001,
        65_535,
    ];
    let mut body = String::new();
    for (i, a) in angles.iter().enumerate() {
        writeln!(
            body,
            "    let a{i}: rot2<u16> = {a};\n    led.set(sin(a{i}) == {});\n    led.set(cos(a{i}) == {});\n",
            dyadic(sin_q15(*a), 15),
            dyadic(cos_q15(*a), 15)
        )
        .unwrap();
    }
    let t = vec![true; angles.len() * 2];
    numeric_task(&body, &t, &t);
}

/// `sqrt` of an integer and of a fixed value reads at the finest scale the 32-bit body holds, and
/// rounds down; `sqrt` of a written number is a constant at 2^-24.
#[test]
fn sqrt_runs_to_the_stated_values() {
    use quartzite_mid::body::model::isqrt;
    // u16: result scale 8; fixed<u16, frac: 8>: result scale 12
    let int = |n: u32| dyadic(i64::from(isqrt(n << 16)), 8);
    let fixed = |m: u32| dyadic(i64::from(isqrt(m << 16)), 12);
    let body = format!(
        "    let a: u16 = 50000;
    let b: u16 = 1;
    let c: u16 = 65535;
    let z: u16 = 0;
    led.set(sqrt(a) == {});
    led.set(sqrt(b) == 1);
    led.set(sqrt(c) == {});
    led.set(sqrt(z) == 0);
    let x: fixed<u16, frac: 8> = 2.0;
    led.set(sqrt(x) == {});
    led.set(sqrt(3).to(fixed<i16, frac: 12>, .floor) == {});",
        int(50_000),
        int(65_535),
        fixed(512),
        dyadic(i64::from(isqrt(3 << 24)), 12),
    );
    let t = vec![true; 6];
    numeric_task(&body, &t, &t);
}
