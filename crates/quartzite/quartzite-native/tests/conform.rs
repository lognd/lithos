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
use quartzite_emu::run_image;
use quartzite_link::{LinkInput, Region, RegionTable, link};
use quartzite_lir::{
    AddressMap, Extent, ForeignCall, ForeignSym, InterpRun, LirTy, LirUnit, LirValue, RamMode,
    ScriptWorld, SectionKind, Symbol, TraceEnd, interpret, parse_unit, print_trace, verify_all,
};
use quartzite_mc::{McTable, thumb};
use quartzite_native::{Backend, native_thumb};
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
    ScriptWorld::new(loads, calls)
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
    }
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

        // The interpreter (LI1, LI2).
        let vb = verify_all(&us, &fs)
            .unwrap_or_else(|r| panic!("e2e/{name}: verify_all refused: {r:?}"));
        let map = address_map(&case);
        let entry = Symbol::new(case.entry.as_str());
        let args = entry_args(&case, &us);
        let run = InterpRun {
            build: &vb,
            entry: &entry,
            args: &args,
            map: &map,
            ram: ram(&case),
            step_limit: case.step_limit,
        };
        let it = interpret(&run, &mut world(&case, &fs))
            .unwrap_or_else(|e| panic!("e2e/{name}: interpret: {e:?}"));
        assert_eq!(
            text(&print_trace(&it)),
            want,
            "e2e/{name}: interpreter trace"
        );
        assert_ne!(
            it.end,
            TraceEnd::StepLimit,
            "corpus e2e/{name}: a step_limit end is malformed for LI5 (interpreter-only)"
        );

        // The backend, then the link.
        let be = native_thumb();
        let objs: Vec<Obj> = us
            .iter()
            .map(|u| {
                let o = be
                    .lower(&vb, u, table())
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
        let regions = region_table(&regions_toml);
        let linked = link(&LinkInput {
            objs: &objs,
            regions: &regions,
            table: table(),
        })
        .unwrap_or_else(|d| panic!("e2e/{name}: link refused: {d:?}"));

        // LI5: the emulator from reset, the same script, the link's address map.
        let et = run_image(
            &linked.image.elf,
            &linked.map,
            &mut world(&case, &fs),
            table(),
        )
        .unwrap_or_else(|e| panic!("e2e/{name}: run_image: {e:?}"));
        assert_eq!(
            text(&print_trace(&et)),
            want,
            "e2e/{name}: emulator trace (LI5, OB3)"
        );
        assert_eq!(
            et, it,
            "e2e/{name}: emulator and interpreter traces as values"
        );
    }
}
