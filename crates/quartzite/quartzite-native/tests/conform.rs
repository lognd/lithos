//! `native_thumb` against the reference interpreter (test plan v0 row 32; slice 1 step A5).
//!
//! Spec: quartzite 29.5.1 LI5 (a backend conforms on a case when its code, run on an emulator with
//! the same script and the linked image's address map, gives the same trace; a `step_limit` end is
//! interpreter-only), 29.5.2 OB3 (every observable event once per path, in `LIR@1` order: a tested
//! property, tested here), 29.5.7 (`e2e` case form, trace text). lithos 14.4 IC-LIR, IC-OBJ.
//! Expected traces are the corpus' `trace.txt` files (`conformance/quartzite/_toolchain/e2e/`).
//!
//! Only `e2e` cases are run: an `interp` case has no `regions.toml`, so it cannot be linked (29.5.7).

use std::path::Path;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_emu::{Emu, run_image};
use quartzite_link::{LinkInput, Linked, Region, RegionTable, link};
use quartzite_lir::{
    AddressMap, Extent, ForeignCall, ForeignSym, Init, InterpRun, LirMemory, LirTrace, LirTy,
    LirUnit, LirValue, RamMode, ScriptWorld, SectionKind, Symbol, TraceEnd, VerifiedBuild,
    interpret_in, parse_unit, print_trace, verify_all,
};
use quartzite_mc::{McTable, thumb};
use quartzite_native::{Backend, InstructionRow, native_thumb_with};
use quartzite_obj::{Obj, ObjRule, validate_obj};

// ---------------------------------------------------------------------------------------------
// Corpus to IC-LIR / IC-OBJ values.

fn hex(s: &str) -> u64 {
    corpus::hex_u64(s).unwrap_or_else(|e| panic!("corpus: {e}"))
}

fn ty(s: &str) -> LirTy {
    match s {
        "i1" => LirTy::I1,
        "i8" => LirTy::I8,
        "i16" => LirTy::I16,
        "i32" => LirTy::I32,
        "i64" => LirTy::I64,
        "f32" => LirTy::F32,
        "f64" => LirTy::F64,
        _ => panic!("corpus: `{s}` is no LIR@1 type"),
    }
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

fn units(dir: &Path) -> Vec<LirUnit> {
    corpus::read_units(dir)
        .unwrap_or_else(|e| panic!("corpus: {e}"))
        .into_iter()
        .map(|(name, bytes)| {
            parse_unit(&bytes).unwrap_or_else(|r| panic!("{}: unit {name}: {r:?}", dir.display()))
        })
        .collect()
}

/// `build.toml` `foreign`; a 41.10a symbol has `space_bits` 32 in this edition (29.5.1, decision
/// N14-Q235).
fn foreign(dir: &Path) -> Vec<ForeignSym> {
    let b = corpus::read_build(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    b.foreign
        .iter()
        .map(|f| ForeignSym {
            sym: Symbol::new(f.sym.as_str()),
            params: f.params.iter().map(|p| ty(p)).collect(),
            result: f.result.as_deref().map(ty),
            space_bits: 32,
        })
        .collect()
}

fn address_map(case: &corpus::CaseToml) -> AddressMap {
    AddressMap {
        symbols: case
            .map
            .symbols
            .iter()
            .map(|(k, v)| (Symbol::new(k.as_str()), hex(v)))
            .collect(),
        stack: Extent {
            lo: hex(&case.map.stack.0),
            hi: hex(&case.map.stack.1),
            load: None,
        },
        extents: case
            .map
            .extents
            .iter()
            .map(|(k, e)| {
                let (region, kind) = k
                    .rsplit_once('.')
                    .unwrap_or_else(|| panic!("corpus: extent key `{k}` is not <region>.<kind>"));
                (
                    (Symbol::new(region), section_kind(kind)),
                    Extent {
                        lo: hex(&e.lo),
                        hi: hex(&e.hi),
                        load: e.load.as_deref().map(hex),
                    },
                )
            })
            .collect(),
    }
}

fn ram(case: &corpus::CaseToml) -> RamMode {
    match case.ram.as_str() {
        "initialised" => RamMode::Initialised,
        "reset" => RamMode::Reset,
        other => panic!("corpus: ram `{other}`"),
    }
}

fn entry_args(case: &corpus::CaseToml, units: &[LirUnit]) -> Vec<LirValue> {
    let f = units
        .iter()
        .flat_map(|u| u.fns.iter())
        .find(|f| f.sym.as_str() == case.entry)
        .unwrap_or_else(|| panic!("corpus: entry `{}` is defined by no unit", case.entry));
    assert_eq!(
        f.params.len(),
        case.args.len(),
        "corpus: args of `{}`",
        case.entry
    );
    f.params
        .iter()
        .zip(&case.args)
        .map(|(p, a)| LirValue {
            ty: p.ty,
            bits: hex(a),
        })
        .collect()
}

/// A fresh world from the case's `script` and `[[foreign]]` (LI1): the interpreter and the emulator
/// each get their own, with the same content (LI5 "the same script").
fn world(case: &corpus::CaseToml, foreign: &[ForeignSym]) -> ScriptWorld {
    let loads = case.script.iter().map(|s| hex(s)).collect();
    let calls = case
        .foreign
        .iter()
        .map(|f| {
            let decl = foreign
                .iter()
                .find(|d| d.sym.as_str() == f.sym)
                .unwrap_or_else(|| panic!("corpus: foreign `{}` not in build.toml", f.sym));
            ForeignCall {
                result: f.result.as_deref().map(|r| LirValue {
                    ty: decl
                        .result
                        .unwrap_or_else(|| panic!("corpus: `{}` is void", f.sym)),
                    bits: hex(r),
                }),
                writes: f
                    .writes
                    .iter()
                    .map(|w| {
                        (
                            hex(&w.addr),
                            corpus::hex_bytes(&w.bytes).unwrap_or_else(|e| panic!("corpus: {e}")),
                        )
                    })
                    .collect(),
            }
        })
        .collect();
    ScriptWorld::new(loads, calls).with_waits(case.waits)
}

/// One run of a case: the entry of an entry run (`None` for the first run) and its trace.
type Run = (Option<Symbol>, LirTrace);

/// The trace file of a case's runs (29.5.7): the first run, then `run @<entry>` and each entry run.
fn print_runs(runs: &[Run]) -> String {
    let mut o = String::new();
    for (entry, t) in runs {
        if let Some(e) = entry {
            o.push_str("run @");
            o.push_str(e.as_str());
            o.push('\n');
        }
        o.push_str(&text(&print_trace(t)));
    }
    o
}

/// The function an `[[then]]` row enters: its `entry`, or the `addr` word at `vector` of the
/// build's `vectors` item (29.5.7).
fn then_entry(row: &corpus::ThenRow, units: &[LirUnit]) -> Symbol {
    if let Some(e) = &row.entry {
        return Symbol::new(e.as_str());
    }
    let k = usize::try_from(row.vector.expect("entry or vector")).expect("small");
    let v = units
        .iter()
        .flat_map(|u| u.data.iter())
        .find(|d| d.vectors)
        .expect("corpus: a `vector` row and no `vectors` item");
    match v.init.get(k) {
        Some(Init::Addr { sym, offset: 0 }) => sym.clone(),
        other => panic!("corpus: vector word {k} names no function: {other:?}"),
    }
}

/// The world of one `[[then]]` run: its script and `waits`, no `[[foreign]]` (29.5.7).
fn then_world(row: &corpus::ThenRow) -> ScriptWorld {
    ScriptWorld::new(row.script.iter().map(|s| hex(s)).collect(), Vec::new()).with_waits(row.waits)
}

/// Every run of a case on the interpreter: the first run, then each `[[then]]` row on the memory
/// the earlier runs left (LI8, LI9).
fn interp_runs(
    vb: &VerifiedBuild<'_>,
    us: &[LirUnit],
    fs: &[ForeignSym],
    case: &corpus::CaseToml,
) -> Vec<Run> {
    let map = address_map(case);
    let mut mem = LirMemory::new(vb, &map, ram(case));
    let entry = Symbol::new(case.entry.as_str());
    let args = entry_args(case, us);
    let run = InterpRun {
        build: vb,
        entry: &entry,
        args: &args,
        map: &map,
        ram: ram(case),
        step_limit: case.step_limit,
    };
    let first = interpret_in(&run, &mut mem, &mut world(case, fs))
        .unwrap_or_else(|e| panic!("interpret: {e:?}"));
    let mut runs = vec![(None, first)];
    for row in &case.then {
        let e = then_entry(row, us);
        for _ in 0..row.times {
            let r = InterpRun {
                entry: &e,
                args: &[],
                ..run
            };
            let t = interpret_in(&r, &mut mem, &mut then_world(row))
                .unwrap_or_else(|err| panic!("interpret @{e}: {err:?}"));
            runs.push((Some(e.clone()), t));
        }
    }
    runs
}

/// Every run of a case on the emulator over the linked image: from reset, then each `[[then]]` row
/// as an entry run at the handler's `fn_addr` (by name from the link's map, or by the word of the
/// image's `vectors` section) on the RAM the earlier runs left (LI5, LI9).
fn emu_runs(
    linked: &Linked,
    us: &[LirUnit],
    fs: &[ForeignSym],
    case: &corpus::CaseToml,
) -> Vec<Run> {
    let mut emu = Emu::new(&linked.image.elf, &linked.map).unwrap_or_else(|e| panic!("emu: {e:?}"));
    let first = emu
        .run_reset(&mut world(case, fs), table())
        .unwrap_or_else(|e| panic!("emu reset run: {e:?}"));
    let mut runs = vec![(None, first)];
    for row in &case.then {
        let e = then_entry(row, us);
        let at = match row.vector {
            Some(k) => u64::from(emu.vector(k)),
            None => *linked
                .map
                .symbols
                .get(&e)
                .unwrap_or_else(|| panic!("the link places no @{e}")),
        };
        for _ in 0..row.times {
            let t = emu
                .run_entry(at, &mut then_world(row), table())
                .unwrap_or_else(|err| panic!("emu entry run @{e}: {err:?}"));
            runs.push((Some(e.clone()), t));
        }
    }
    runs
}

/// Lower every unit with `native_thumb`, validate each record, link in unit order.
fn lower_and_link(
    name: &str,
    vb: &VerifiedBuild<'_>,
    us: &[LirUnit],
    regions: &RegionTable,
) -> Linked {
    let be = native_thumb_with(&cortex_m4_rows());
    let objs: Vec<Obj> = us
        .iter()
        .map(|u| {
            let o = be
                .lower(vb, u, table())
                .unwrap_or_else(|d| panic!("e2e/{name}: lower {}: {d:?}", u.name));
            assert_eq!(
                validate_obj(&o, Some(u), table()),
                Vec::<ObjRule>::new(),
                "e2e/{name}: record of unit {} validates",
                u.name
            );
            o
        })
        .collect();
    link(&LinkInput {
        objs: &objs,
        regions,
        table: table(),
    })
    .unwrap_or_else(|d| panic!("e2e/{name}: link refused: {d:?}"))
}

fn region_table(r: &corpus::RegionsToml) -> RegionTable {
    RegionTable {
        arch: Symbol::new(r.arch.as_str()),
        regions: r
            .regions
            .iter()
            .map(|g| Region {
                name: Symbol::new(g.name.as_str()),
                space: Symbol::new(g.space.as_str()),
                lo: hex(&g.lo),
                hi: hex(&g.hi),
                caps: g.caps.iter().map(|c| Symbol::new(c.as_str())).collect(),
            })
            .collect(),
        place: r
            .place
            .iter()
            .map(|(k, v)| (Symbol::new(k.as_str()), Symbol::new(v.as_str())))
            .collect(),
        stack_region: Symbol::new(r.stack_region.as_str()),
        stack_size: hex(&r.stack_size),
        stack_top: None,
    }
}

/// The `instructions` record of the Cortex-M4 fixture (`_fixtures/g4/cortex_m4.qzp`).
fn cortex_m4_rows() -> Vec<InstructionRow> {
    // smull and smlal: placeholder cycles, not verified (this test checks code and trace, not timing)
    [
        ("muls", 1, 1),
        ("sdiv", 2, 12),
        ("udiv", 2, 12),
        ("smull", 1, 1),
        ("smlal", 1, 1),
    ]
    .into_iter()
    .map(|(row, cycles_lo, cycles_hi)| InstructionRow {
        row: Symbol::new(row),
        cycles_lo,
        cycles_hi,
    })
    .collect()
}

fn table() -> &'static McTable {
    thumb()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

// ---------------------------------------------------------------------------------------------
// Row 32.

/// Row 32 (LI5, OB3). For every `e2e` case: the interpreter's printed trace is `trace.txt` (the
/// meaning, LI1, LI2) and does not end `step_limit` (such a case is malformed for LI5); each unit is
/// lowered by `native_thumb` into a record that validates; the records are linked in unit order with
/// the case's `regions.toml`; the emulator, run on the image from reset with the same script and the
/// link's address map, gives the same trace, as a value and as bytes.
#[test]
fn native_trace_equals_interpreter_trace_on_the_corpus() {
    let cases = corpus::cases(CaseKind::E2e);
    assert!(
        cases.iter().any(|c| c.name == "skeleton"),
        "corpus: e2e/skeleton (29.5.7) is missing"
    );
    for c in cases {
        let name = &c.name;
        let us = units(&c.path);
        let fs = foreign(&c.path);
        let case = corpus::read_case(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        let want = text(&corpus::read_trace(&c.path).unwrap_or_else(|e| panic!("corpus: {e}")));
        let regions_toml = corpus::read_regions(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        let order: Vec<&str> = us.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(
            regions_toml.unit_order, order,
            "corpus e2e/{name}: regions.toml unit_order is build.toml unit_order"
        );

        // The interpreter (LI1, LI2), every run of the case (LI8, LI9).
        let vb = verify_all(&us, &fs)
            .unwrap_or_else(|r| panic!("e2e/{name}: verify_all refused: {r:?}"));
        let it = interp_runs(&vb, &us, &fs, &case);
        assert_eq!(print_runs(&it), want, "e2e/{name}: interpreter trace");
        for (_, t) in &it {
            assert_ne!(
                t.end,
                TraceEnd::StepLimit,
                "corpus e2e/{name}: a step_limit end is malformed for LI5 (interpreter-only)"
            );
        }

        // The backend, then the link.
        let linked = lower_and_link(name, &vb, &us, &region_table(&regions_toml));

        // LI5: the emulator from reset, the same script, the link's address map.
        let et = emu_runs(&linked, &us, &fs, &case);
        assert_eq!(
            print_runs(&et),
            want,
            "e2e/{name}: emulator trace (LI5, OB3)"
        );
        assert_eq!(
            et, it,
            "e2e/{name}: emulator and interpreter traces as values"
        );
        // `run_image` is the reset run of a fresh `Emu`.
        let ri = run_image(
            &linked.image.elf,
            &linked.map,
            &mut world(&case, &fs),
            table(),
        )
        .unwrap_or_else(|e| panic!("e2e/{name}: run_image: {e:?}"));
        assert_eq!(ri, et[0].1, "e2e/{name}: run_image is the reset run");
    }
}

/// Row 77 (LI5, LI8, LI9; decisions N14-Q242, N14-Q243): on every `e2e` case with an idle end or
/// entry runs, each run on the emulator equals the interpreter's run as a value, in order: the
/// reset run ends `end idle` at its `waits`-th `wfi`, and each entry run starts at the handler's
/// `fn_addr` on the RAM the earlier runs left and ends `end ret` at the profile's `entry_return`.
/// At least one case enters a handler by its `vectors` slot (`e2e/then_counter`).
#[test]
fn entry_runs_on_the_image_equal_the_interpreter() {
    let cases: Vec<_> = corpus::cases(CaseKind::E2e)
        .into_iter()
        .filter(|c| {
            let case = corpus::read_case(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
            case.waits > 0 || !case.then.is_empty()
        })
        .collect();
    assert!(
        cases.iter().any(|c| c.name == "then_counter"),
        "corpus: e2e/then_counter (slice 2 plan, section 7 C) is missing"
    );
    let mut by_vector = 0;
    for c in cases {
        let name = &c.name;
        let us = units(&c.path);
        let fs = foreign(&c.path);
        let case = corpus::read_case(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        let regions_toml = corpus::read_regions(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        let vb = verify_all(&us, &fs)
            .unwrap_or_else(|r| panic!("e2e/{name}: verify_all refused: {r:?}"));
        let it = interp_runs(&vb, &us, &fs, &case);
        let linked = lower_and_link(name, &vb, &us, &region_table(&regions_toml));
        let et = emu_runs(&linked, &us, &fs, &case);
        let expected_runs = 1 + case.then.iter().map(|r| r.times).sum::<u64>();
        assert_eq!(
            it.len() as u64,
            expected_runs,
            "e2e/{name}: interpreter runs"
        );
        assert_eq!(et.len(), it.len(), "e2e/{name}: emulator runs");
        for (k, (e, i)) in et.iter().zip(&it).enumerate() {
            assert_eq!(e, i, "e2e/{name}: run {k}");
        }
        if case.waits > 0 {
            assert_eq!(
                it[0].1.end,
                TraceEnd::Idle,
                "e2e/{name}: the reset run ends idle"
            );
        }
        for (_, t) in &it[1..] {
            if let TraceEnd::Ret(v) = &t.end {
                assert!(v.is_none(), "e2e/{name}: an entry is () -> void");
            }
        }
        by_vector += case.then.iter().filter(|r| r.vector.is_some()).count();
        assert_eq!(
            print_runs(&et),
            text(&corpus::read_trace(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"))),
            "e2e/{name}: emulator runs print trace.txt"
        );
    }
    assert!(
        by_vector > 0,
        "corpus: no e2e case enters a handler by its vector slot"
    );
}
