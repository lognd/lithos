//! `startup_unit` (test plan v0 rows 30, 31; slice 1 step A5).
//!
//! Spec: quartzite 29.5.5 (startup and the vector table as `LIR@1`), 29.5.1 (Linker-defined symbols,
//! LV13, LV14, LI6 `reset` runs), 29.5.2 LK8; lithos 14.4 IC-OBJ (`StartupSpec`, `startup_unit`).
//! The app unit, address map and expected traces are the corpus cases `interp/startup_copy_zero`,
//! `interp/startup_data_not_copied` and `interp/startup_bss_not_zeroed`.
//!
//! How `StartupSpec` is read (29.5.5, decision N14-Q239): the unit is named `startup`, context
//! `boot`; `vectors[0]` is the reset slot (Thumb: word 1 of the table) and names the one function
//! the generator defines; `entry` is a function of another unit, called once after the init steps.

use std::collections::BTreeMap;
use std::path::PathBuf;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_lir::{
    AddressMap, BoundKind, DataKind, Extent, Init, InterpRun, LirTrace, LirUnit, Op, RamMode,
    ScriptWorld, SectionKind, Symbol, TraceEvent, interpret, parse_unit, print_trace, print_unit,
    verify_all,
};
use quartzite_rt::{Idle, InitStep, StartupSpec, startup_unit};

fn hex(s: &str) -> u64 {
    corpus::hex_u64(s).unwrap_or_else(|e| panic!("corpus: {e}"))
}

fn section_kind(s: &str) -> SectionKind {
    match s {
        "vectors" => SectionKind::Vectors,
        "code" => SectionKind::Code,
        "rodata" => SectionKind::Rodata,
        "data" => SectionKind::Data,
        "bss" => SectionKind::Bss,
        "noinit" => SectionKind::Noinit,
        _ => panic!("corpus: `{s}` is no section kind"),
    }
}

fn case_dir(name: &str) -> PathBuf {
    corpus::find(CaseKind::Interp, name)
        .unwrap_or_else(|| panic!("corpus: interp/{name} is missing"))
        .path
}

/// The non-startup units of a corpus case (the generated unit replaces `startup`).
fn app_units(name: &str) -> Vec<LirUnit> {
    corpus::read_units(&case_dir(name))
        .unwrap_or_else(|e| panic!("corpus: {e}"))
        .into_iter()
        .filter(|(n, _)| n != "startup")
        .map(|(n, b)| parse_unit(&b).unwrap_or_else(|r| panic!("interp/{name}: unit {n}: {r:?}")))
        .collect()
}

fn address_map(case: &corpus::CaseToml) -> AddressMap {
    let symbols = case
        .map
        .symbols
        .iter()
        .map(|(k, v)| (Symbol::new(k.as_str()), hex(v)))
        .collect();
    let extents = case
        .map
        .extents
        .iter()
        .map(|(k, e)| {
            let (region, kind) = k
                .rsplit_once('.')
                .unwrap_or_else(|| panic!("corpus: extent key `{k}`"));
            (
                (Symbol::new(region), section_kind(kind)),
                Extent {
                    lo: hex(&e.lo),
                    hi: hex(&e.hi),
                    load: e.load.as_deref().map(hex),
                },
            )
        })
        .collect();
    AddressMap {
        symbols,
        stack: Extent {
            lo: hex(&case.map.stack.0),
            hi: hex(&case.map.stack.1),
            load: None,
        },
        extents,
    }
}

/// The spec of the corpus cases: Thumb, one space `mem`, RAM region `sram`.
fn spec(init: Vec<InitStep>) -> StartupSpec {
    StartupSpec {
        arch: Symbol::new("thumbv7em"),
        space: Symbol::new("mem"),
        vectors: vec![Some(Symbol::new("reset"))],
        init,
        entry: Symbol::new("main"),
        idle: Idle::Wait,
    }
}

fn sram() -> Symbol {
    Symbol::new("sram")
}

fn copy_and_zero() -> Vec<InitStep> {
    vec![
        InitStep::Copy { region: sram() },
        InitStep::Zero { region: sram() },
    ]
}

/// The one `vectors` item of a unit.
fn vectors_item(u: &LirUnit) -> &quartzite_lir::LirData {
    let vs: Vec<_> = u.data.iter().filter(|d| d.vectors).collect();
    assert_eq!(
        vs.len(),
        1,
        "the startup unit holds exactly one `vectors` item (LV13, 29.5.5)"
    );
    vs[0]
}

/// Identity (29.5.5; 29.5.1 Unit: the startup unit is the unit named `startup`): name, context, and
/// the one function the generator defines, named by the reset slot.
fn assert_identity(s: &StartupSpec, u: &LirUnit) {
    assert_eq!(u.name.as_str(), "startup", "the unit is named `startup`");
    assert_eq!(u.context.as_str(), "boot", "its context is `boot`");
    let reset = s.vectors[0].clone().expect("the reset slot is named");
    let defined: Vec<&Symbol> = u.fns.iter().map(|f| &f.sym).collect();
    assert_eq!(
        defined,
        vec![&reset],
        "the generator defines the reset function and no other"
    );
    assert!(u.fns[0].noreturn, "the reset function is noreturn");
}

/// Row 30 (29.5.5, LV13, LV14): the generated unit is plain canonical `LIR@1` that passes
/// `verify_all` with the program's units; its one `vectors` item is the initial stack pointer word
/// `addr @__lk.stack.hi` and one `addr @<handler>` word per vector; each `init:` step is a loop with a
/// `bound .. extent <region>.<kind> <step>` row; the idle loop's header carries `bound .. unbounded` in
/// a `noreturn` function; startup calls no helper.
#[test]
#[allow(clippy::many_single_char_names)] // s spec, u unit, v vector item, b bound, f fn, i instr
fn startup_and_vectors_are_lir_units_that_verify() {
    let s = spec(copy_and_zero());
    let u = startup_unit(&s);

    assert_identity(&s, &u);

    // Canonical text: print then parse gives the same unit back (LV10).
    let text = print_unit(&u);
    let back =
        parse_unit(&text).unwrap_or_else(|r| panic!("generated text is not canonical: {r:?}"));
    assert_eq!(
        back, u,
        "parse_unit(print_unit(startup_unit(..))) is the unit"
    );

    // Verifies with the program's units (every per-unit and whole-build clause).
    let mut units = vec![u.clone()];
    units.extend(app_units("startup_copy_zero"));
    if let Err(rs) = verify_all(&units, &[]) {
        panic!("the generated startup unit is refused: {rs:?}");
    }

    // The vector table (29.5.5, 29.5.1 Data).
    let v = vectors_item(&u);
    assert_eq!(
        v.init.len(),
        1 + s.vectors.len(),
        "one stack pointer word and one word per vector"
    );
    assert_eq!(
        v.init[0],
        Init::Addr {
            sym: Symbol::new("__lk.stack.hi"),
            offset: 0
        },
        "the first word is addr @__lk.stack.hi"
    );
    for (k, slot) in s.vectors.iter().enumerate() {
        if let Some(h) = slot {
            assert_eq!(
                v.init[k + 1],
                Init::Addr {
                    sym: h.clone(),
                    offset: 0
                },
                "vector word {} is addr @{h}",
                k + 1
            );
        }
    }

    // Every space the unit names is the spec's.
    for sp in &u.spaces {
        assert_eq!(sp.name, s.space, "the unit names only the spec's space");
    }

    // One `extent` bound per init step, between the LK8 symbols (29.5.5; LV14 step 1, 2 or 4).
    for (step, kind) in [(&s.init[0], DataKind::Data), (&s.init[1], DataKind::Bss)] {
        let region = match step {
            InitStep::Copy { region } | InitStep::Zero { region } => region,
        };
        let found = u.bounds.iter().any(|b| match &b.bound {
            BoundKind::Extent {
                region: r,
                kind: k,
                step,
            } => r == region && *k == kind && matches!(step, 1 | 2 | 4),
            _ => false,
        });
        assert!(
            found,
            "no `bound .. extent {region}.{kind:?} <step>` row for {step:?}"
        );
    }

    // The idle loop: an `unbounded` header in a `noreturn` function (LV11).
    let unbounded: Vec<_> = u
        .bounds
        .iter()
        .filter(|b| b.bound == BoundKind::Unbounded)
        .collect();
    assert!(
        !unbounded.is_empty(),
        "the idle loop's header carries bound .. unbounded"
    );
    for b in unbounded {
        let f = u
            .fns
            .iter()
            .find(|f| f.sym == b.func)
            .unwrap_or_else(|| panic!("bound names no function: {b:?}"));
        assert!(
            f.noreturn,
            "@{} holds an unbounded loop and is noreturn",
            f.sym
        );
    }

    // Startup calls no helper (29.5.5): every callee is its own function or the entry.
    let own: Vec<&Symbol> = u.fns.iter().map(|f| &f.sym).collect();
    for f in &u.fns {
        for b in &f.blocks {
            for i in &b.instrs {
                match &i.op {
                    Op::Call { callee, .. } => assert!(
                        own.contains(&callee) || *callee == s.entry,
                        "startup calls @{callee}, which is neither its own nor the entry"
                    ),
                    Op::CallSet { .. } => panic!("startup holds a call_set"),
                    _ => {}
                }
            }
        }
    }
}

/// The run's events without intrinsics (their sequence is the generator's choice: 29.5.5 fixes
/// only that the stack pointer and the mask go through them), and the end.
fn observable(t: &LirTrace) -> LirTrace {
    LirTrace {
        events: t
            .events
            .iter()
            .filter(|e| matches!(e, TraceEvent::Access { .. } | TraceEvent::Foreign { .. }))
            .cloned()
            .collect(),
        end: t.end.clone(),
    }
}

/// Row 31 (LI6 `reset` runs, LK8): in a `reset` run from the reset vector, the generated startup
/// copies each `data` extent from its load image and zeroes each `bss` extent, so the program reads
/// its initial bytes and zeros; a step left out leaves the bytes unwritten and the first read is
/// `fact_violated(ram_init)`. Expected traces: the corpus cases (intrinsic lines dropped).
#[test]
fn startup_copies_data_and_zeroes_bss_in_a_reset_run() {
    let cases: [(&str, Vec<InitStep>); 3] = [
        ("startup_copy_zero", copy_and_zero()),
        (
            "startup_data_not_copied",
            vec![InitStep::Zero { region: sram() }],
        ),
        (
            "startup_bss_not_zeroed",
            vec![InitStep::Copy { region: sram() }],
        ),
    ];
    for (name, init) in cases {
        let dir = case_dir(name);
        let case = corpus::read_case(&dir).unwrap_or_else(|e| panic!("corpus: {e}"));
        assert_eq!(
            case.ram, "reset",
            "interp/{name}: a startup case is a reset run"
        );
        let want = corpus::read_trace(&dir).unwrap_or_else(|e| panic!("corpus: {e}"));
        assert!(
            !String::from_utf8_lossy(&want).contains("intrinsic "),
            "interp/{name}: trace.txt holds no intrinsic line, so it compares with observable()"
        );

        let s = spec(init);
        let startup = startup_unit(&s);
        // The run starts where Thumb resets: the function of vector word 1.
        let entry = match vectors_item(&startup).init.get(1) {
            Some(Init::Addr { sym, offset: 0 }) => sym.clone(),
            other => panic!("vector word 1 is no function address: {other:?}"),
        };

        let mut units = vec![startup];
        units.extend(app_units(name));
        let vb =
            verify_all(&units, &[]).unwrap_or_else(|rs| panic!("interp/{name}: refused: {rs:?}"));

        // The case's map, plus an address for each generated function the case does not name.
        let mut map = address_map(&case);
        let mut next = 0x0800_0301_u64;
        let missing: Vec<Symbol> = units[0]
            .fns
            .iter()
            .map(|f| f.sym.clone())
            .filter(|f| !map.symbols.contains_key(f))
            .collect();
        let mut extra = BTreeMap::new();
        for f in missing {
            extra.insert(f, next);
            next += 0x100;
        }
        map.symbols.extend(extra);

        let run = InterpRun {
            build: &vb,
            entry: &entry,
            args: &[],
            map: &map,
            ram: RamMode::Reset,
            step_limit: case.step_limit,
        };
        let loads = case.script.iter().map(|s| hex(s)).collect();
        let mut w = ScriptWorld::new(loads, Vec::new());
        let t = interpret(&run, &mut w).unwrap_or_else(|e| panic!("interp/{name}: {e:?}"));
        assert_eq!(
            String::from_utf8_lossy(&print_trace(&observable(&t))),
            String::from_utf8_lossy(&want),
            "interp/{name}: reset run of the generated startup"
        );
    }
}
