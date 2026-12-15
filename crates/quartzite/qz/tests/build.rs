//! `qz::build_units` over the toolchain corpus (test plan v0 rows 20, 27, 28, 29; slice 1 step A4).
//!
//! Spec: quartzite 29.5.1 (Verifier, LI5), 29.5.2 (OB6), 29.5.3 (AN2, AN3), 29.5.7 (`e2e` case form,
//! Record encoding); lithos 14.4 IC-OBJ (`build_units`, `BuildFailure`). Every expected value comes
//! from the corpus (`conformance/quartzite/_toolchain/e2e/`, `lir/refuse/`) or from those rules.

use std::collections::BTreeMap;
use std::path::Path;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_emit::{An3, VerifyDefect, verify_image};
use quartzite_emu::Emu;
use quartzite_link::{Linked, Region, RegionTable};
use quartzite_lir::{
    AddressMap, Extent, ForeignCall, ForeignSym, Init, InterpRun, LirMemory, LirRule, LirTrace,
    LirTy, LirUnit, LirValue, RamMode, ScriptWorld, SectionKind, Symbol, VerifiedBuild,
    interpret_in, parse_unit, print_trace, print_unit, verify_all,
};
use quartzite_mc::{McTable, thumb};
use quartzite_native::{InstructionRow, native_thumb, native_thumb_with};
use quartzite_obj::{
    Backend, BackendDefect, BlockEnd, Obj, SectionContents, annotation_to_json, obj_to_json,
};
use qz::{BuildFailure, build_units};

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

fn rule(s: &str) -> LirRule {
    match s {
        "LV1" => LirRule::LV1,
        "LV2" => LirRule::LV2,
        "LV3" => LirRule::LV3,
        "LV4" => LirRule::LV4,
        "LV5" => LirRule::LV5,
        "LV6" => LirRule::LV6,
        "LV7" => LirRule::LV7,
        "LV8" => LirRule::LV8,
        "LV9" => LirRule::LV9,
        "LV10" => LirRule::LV10,
        "LV11" => LirRule::LV11,
        "LV12" => LirRule::LV12,
        "LV13" => LirRule::LV13,
        "LV14" => LirRule::LV14,
        "LV15" => LirRule::LV15,
        _ => panic!("corpus: `{s}` is no LV rule"),
    }
}

/// The units of a case, parsed, in `unit_order`.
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

/// A fresh world from the case's `script` and `[[foreign]]`.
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
        o.push_str(&printed(t));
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

/// Every run of an `e2e` case on the interpreter (LI8, LI9).
fn interp_runs(e: &E2e, vb: &VerifiedBuild<'_>, map: &AddressMap) -> Vec<Run> {
    let mut mem = LirMemory::new(vb, map, ram(&e.case));
    let entry = Symbol::new(e.case.entry.as_str());
    let args = entry_args(&e.case, &e.units);
    let run = InterpRun {
        build: vb,
        entry: &entry,
        args: &args,
        map,
        ram: ram(&e.case),
        step_limit: e.case.step_limit,
    };
    let first = interpret_in(&run, &mut mem, &mut world(&e.case, &e.foreign))
        .unwrap_or_else(|err| panic!("e2e/{}: interpret: {err:?}", e.name));
    let mut runs = vec![(None, first)];
    for row in &e.case.then {
        let at = then_entry(row, &e.units);
        for _ in 0..row.times {
            let r = InterpRun {
                entry: &at,
                args: &[],
                ..run
            };
            let t = interpret_in(&r, &mut mem, &mut then_world(row))
                .unwrap_or_else(|err| panic!("e2e/{}: interpret @{at}: {err:?}", e.name));
            runs.push((Some(at.clone()), t));
        }
    }
    runs
}

/// Every run of an `e2e` case on the emulator over the built image (LI5, LI9).
fn emu_runs(e: &E2e, linked: &Linked) -> Vec<Run> {
    let mut emu = Emu::new(&linked.image.elf, &linked.map)
        .unwrap_or_else(|err| panic!("e2e/{}: emu: {err:?}", e.name));
    let first = emu
        .run_reset(&mut world(&e.case, &e.foreign), table())
        .unwrap_or_else(|err| panic!("e2e/{}: emu reset run: {err:?}", e.name));
    let mut runs = vec![(None, first)];
    for row in &e.case.then {
        let sym = then_entry(row, &e.units);
        let at = match row.vector {
            Some(k) => u64::from(emu.vector(k)),
            None => *linked
                .map
                .symbols
                .get(&sym)
                .unwrap_or_else(|| panic!("e2e/{}: the link places no @{sym}", e.name)),
        };
        for _ in 0..row.times {
            let t = emu
                .run_entry(at, &mut then_world(row), table())
                .unwrap_or_else(|err| panic!("e2e/{}: emu entry run @{sym}: {err:?}", e.name));
            runs.push((Some(sym.clone()), t));
        }
    }
    runs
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

/// Everything an `e2e` case holds.
struct E2e {
    name: String,
    units: Vec<LirUnit>,
    foreign: Vec<ForeignSym>,
    case: corpus::CaseToml,
    trace: Vec<u8>,
    regions_toml: corpus::RegionsToml,
    regions: RegionTable,
}

fn load_e2e(c: &corpus::Case) -> E2e {
    let units = units(&c.path);
    let foreign = foreign(&c.path);
    let case = corpus::read_case(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let trace = corpus::read_trace(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let regions_toml = corpus::read_regions(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let order: Vec<&str> = units.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(
        regions_toml.unit_order, order,
        "corpus {}: regions.toml unit_order is build.toml unit_order",
        c.name
    );
    let regions = region_table(&regions_toml);
    E2e {
        name: c.name.clone(),
        units,
        foreign,
        case,
        trace,
        regions_toml,
        regions,
    }
}

fn e2e_cases() -> Vec<corpus::Case> {
    let cs = corpus::cases(CaseKind::E2e);
    assert!(
        cs.iter().any(|c| c.name == "skeleton"),
        "corpus: e2e/skeleton (29.5.7) is missing"
    );
    cs
}

fn skeleton() -> E2e {
    load_e2e(&corpus::find(CaseKind::E2e, "skeleton").expect("corpus: e2e/skeleton"))
}

fn table() -> &'static McTable {
    thumb()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn printed(t: &LirTrace) -> String {
    text(&print_trace(t))
}

// ---------------------------------------------------------------------------------------------
// Row 20.

/// Row 20 (all three contracts; 29.5.7 `e2e` form): over every `e2e` case, the interpreter gives
/// `trace.txt`; `build_units` (verify, backend, link, stage 9) succeeds; the emulator on the image
/// from reset, and at each `[[then]]` entry (LI8, LI9), gives `trace.txt` (LI5); the RAM addresses of
/// the link's address map equal `[map]`. A from-source case (`source.toml`) is no case here.
#[test]
fn a_hand_written_lir_build_becomes_a_verified_image() {
    for c in e2e_cases() {
        let e = load_e2e(&c);
        let want = text(&e.trace);

        // The interpreter's trace is the meaning (LI1, LI2).
        let vb: VerifiedBuild<'_> = verify_all(&e.units, &e.foreign)
            .unwrap_or_else(|r| panic!("e2e/{}: verify_all refused: {r:?}", e.name));
        let map = address_map(&e.case);
        let it = interp_runs(&e, &vb, &map);
        assert_eq!(print_runs(&it), want, "e2e/{}: interpreter trace", e.name);

        // The build.
        let linked: Linked = build_units(
            &e.units,
            &e.foreign,
            &native_thumb_with(&cortex_m4_rows()),
            &e.regions,
            table(),
        )
        .unwrap_or_else(|f| panic!("e2e/{}: build_units failed: {f:?}", e.name));
        verify_image(&linked.image.elf, &linked.annotation, table())
            .unwrap_or_else(|d| panic!("e2e/{}: stage 9 refused the built image: {d:?}", e.name));

        // LI5: the emulator, from reset and at each entry, with the same scripts and the link's
        // address map.
        let et = emu_runs(&e, &linked);
        assert_eq!(
            print_runs(&et),
            want,
            "e2e/{}: emulator trace (LI5)",
            e.name
        );

        // RAM addresses of the link equal `[map]`; code and load addresses are the backend's choice
        // (29.5.7: "the code addresses of [map] are used by the interpreter run only").
        let rw: Vec<(u64, u64)> = e
            .regions_toml
            .regions
            .iter()
            .filter(|g| g.caps.iter().any(|c| c == "rw"))
            .map(|g| (hex(&g.lo), hex(&g.hi)))
            .collect();
        let in_ram = |a: u64| rw.iter().any(|&(lo, hi)| lo <= a && a < hi);
        assert_eq!(
            linked.map.stack.lo, map.stack.lo,
            "e2e/{}: stack lo",
            e.name
        );
        assert_eq!(
            linked.map.stack.hi, map.stack.hi,
            "e2e/{}: stack hi",
            e.name
        );
        for (sym, &addr) in &map.symbols {
            if in_ram(addr) {
                assert_eq!(
                    linked.map.symbols.get(sym),
                    Some(&addr),
                    "e2e/{}: RAM symbol {sym}",
                    e.name
                );
            }
        }
        for (key, ext) in &map.extents {
            let got = linked
                .map
                .extents
                .get(key)
                .unwrap_or_else(|| panic!("e2e/{}: link defines no extent {key:?}", e.name));
            assert_eq!(
                (got.lo, got.hi),
                (ext.lo, ext.hi),
                "e2e/{}: extent {key:?}",
                e.name
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Row 27.

fn assert_refused_naming(got: Result<Linked, BuildFailure>, rule: LirRule, unit: &str, what: &str) {
    match got {
        Err(BuildFailure::LirRefused(rs)) => {
            assert!(!rs.is_empty(), "{what}: LirRefused with no refusal");
            for r in &rs {
                assert_eq!(r.rule, rule, "{what}: refusal {r:?} names another rule");
                assert_eq!(
                    r.unit.as_str(),
                    unit,
                    "{what}: refusal {r:?} names another unit"
                );
            }
        }
        Err(other) => panic!("{what}: want LirRefused (a tool defect of stage 6), got {other:?}"),
        Ok(_) => panic!("{what}: a refused unit was built"),
    }
}

/// Row 27 (29.5.1 Verifier): a unit that breaks a rule is refused before any backend runs, as a
/// defect of stage 6 (`BuildFailure::LirRefused`, never `Link`), naming exactly the broken rule in
/// that unit. In process: the skeleton with one `span` row dropped (LV7). From the corpus: every
/// `lir/refuse` case but LV10 (its unit does not parse; `parse_unit` is the function under test).
#[test]
fn a_refused_lir_unit_is_a_tool_defect_naming_the_rule() {
    let s = skeleton();

    // LV7: each instruction has one `span` row. Drop the span of `tick`'s terminator.
    let mut lv7 = s.units.clone();
    let app = lv7
        .iter_mut()
        .find(|u| u.name.as_str() == "app")
        .expect("unit app");
    let before = app.spans.len();
    app.spans
        .retain(|r| !(r.func.as_str() == "tick" && r.at.block == 0 && r.at.line == 6));
    assert_eq!(
        app.spans.len(),
        before - 1,
        "skeleton: span @tick b0.6 exists"
    );
    let got = build_units(&lv7, &s.foreign, &native_thumb(), &s.regions, table());
    assert_refused_naming(got, LirRule::LV7, "app", "skeleton minus span @tick b0.6");

    // The corpus refusals (owed by test plan step A1).
    let refuse: Vec<_> = corpus::cases(CaseKind::LirRefuse)
        .into_iter()
        .filter(|c| !c.name.starts_with("LV10_"))
        .collect();
    assert!(
        !refuse.is_empty(),
        "corpus: no lir/refuse case besides LV10 (owed by step A1, 29.5.7)"
    );
    for c in refuse {
        let exp = corpus::read_refuse_expect(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
        let us = units(&c.path);
        let fs = foreign(&c.path);
        let got = build_units(&us, &fs, &native_thumb(), &s.regions, table());
        assert_refused_naming(
            got,
            rule(&exp.rule),
            &exp.unit,
            &format!("lir/refuse/{}", c.name),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Row 28.

/// A backend that lowers with `native_thumb` and then changes the `Obj@1` of one unit: the seam of
/// IC-OBJ through which a wrong record reaches the linker and stage 9.
struct Tamper<B, F> {
    inner: B,
    unit: &'static str,
    edit: F,
}

impl<B: Backend, F: Fn(&mut Obj)> Backend for Tamper<B, F> {
    fn id(&self) -> Symbol {
        self.inner.id()
    }

    fn lower(
        &self,
        build: &VerifiedBuild<'_>,
        unit: &LirUnit,
        table: &McTable,
    ) -> Result<Obj, BackendDefect> {
        let mut o = self.inner.lower(build, unit, table)?;
        if o.unit.as_str() == self.unit {
            (self.edit)(&mut o);
        }
        Ok(o)
    }
}

fn stage9_defects(got: Result<Linked, BuildFailure>, what: &str) -> Vec<VerifyDefect> {
    match got {
        Err(BuildFailure::Stage9(ds)) => ds,
        Err(other) => panic!("{what}: want Stage9 (a compiler defect), got {other:?}"),
        Ok(_) => panic!("{what}: stage 9 passed an image that does not match its annotation"),
    }
}

/// Row 28 (AN2, AN3): an image that disagrees with its annotation fails the build at stage 9 as a
/// tool defect (`BuildFailure::Stage9`), never as a pass. Two disagreements through the backend
/// seam on the skeleton: (a) the `ret` row of `tick` claims `end: trap` (AN3: "a row whose last
/// instruction does not match its `end`"); (b) two code bytes appended to `app`'s code section with
/// no `block_map` row (AN2: an executable byte in no `blocks` row).
#[test]
fn binary_verifier_mismatch_is_tool_defect() {
    let s = skeleton();

    // (a) AN3 end mismatch.
    let end_lie = Tamper {
        inner: native_thumb(),
        unit: "app",
        edit: |o: &mut Obj| {
            let row = o
                .block_map
                .iter_mut()
                .find(|r| r.func.as_str() == "tick" && r.end == Some(BlockEnd::Ret))
                .expect("tick has a block row whose end is ret");
            row.end = Some(BlockEnd::Trap);
        },
    };
    let ds = stage9_defects(
        build_units(&s.units, &s.foreign, &end_lie, &s.regions, table()),
        "ret row relabelled trap",
    );
    assert!(
        ds.iter().any(|d| matches!(
            d,
            VerifyDefect::AN3 {
                why: An3::EndMismatch,
                ..
            }
        )),
        "want AN3 EndMismatch, got {ds:?}"
    );

    // (b) AN2 unprovenanced executable bytes.
    let extra = Tamper {
        inner: native_thumb(),
        unit: "app",
        edit: |o: &mut Obj| {
            let sec = o
                .sections
                .iter_mut()
                .rev()
                .find(|s| s.kind == SectionKind::Code)
                .expect("app has a code section");
            match &mut sec.contents {
                SectionContents::Bytes(b) => b.extend_from_slice(&[0, 0]),
                SectionContents::Size(_) => panic!("a code section holds bytes"),
            }
        },
    };
    let ds = stage9_defects(
        build_units(&s.units, &s.foreign, &extra, &s.regions, table()),
        "two code bytes in no block_map row",
    );
    assert!(
        ds.iter().any(|d| matches!(d, VerifyDefect::AN2 { .. })),
        "want AN2 (Q94421 image_object_unprovenanced), got {ds:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Row 29.

/// The bytes one run produces: printed units, `Obj@1` JSON per unit, ELF image, annotation JSON.
#[derive(Debug, PartialEq, Eq)]
struct RunBytes {
    lir: Vec<Vec<u8>>,
    objs: BTreeMap<String, Vec<u8>>,
    elf: Vec<u8>,
    ann: Vec<u8>,
}

fn one_run(c: &corpus::Case) -> RunBytes {
    let e = load_e2e(c);
    let lir: Vec<Vec<u8>> = e.units.iter().map(print_unit).collect();
    let files = corpus::read_units(&c.path).unwrap_or_else(|err| panic!("corpus: {err}"));
    for ((name, file), p) in files.iter().zip(&lir) {
        assert_eq!(
            text(p),
            text(file),
            "e2e/{}: print_unit of {name} is the file (LV10)",
            e.name
        );
    }
    let vb = verify_all(&e.units, &e.foreign)
        .unwrap_or_else(|r| panic!("e2e/{}: verify_all refused: {r:?}", e.name));
    let be = native_thumb_with(&cortex_m4_rows());
    let objs = e
        .units
        .iter()
        .map(|u| {
            let o = be
                .lower(&vb, u, table())
                .unwrap_or_else(|d| panic!("e2e/{}: lower {}: {d:?}", e.name, u.name));
            (u.name.as_str().to_owned(), obj_to_json(&o))
        })
        .collect();
    let linked = build_units(&e.units, &e.foreign, &be, &e.regions, table())
        .unwrap_or_else(|f| panic!("e2e/{}: build_units failed: {f:?}", e.name));
    RunBytes {
        lir,
        objs,
        elf: linked.image.elf,
        ann: annotation_to_json(&linked.annotation),
    }
}

/// Row 29 (OB6, LK7; 29.5.7 "The double-run gate compares these bytes"): two runs over every `e2e`
/// case on one host give equal `LIR@1` text, `Obj@1` records, image and annotation bytes.
#[test]
fn double_run_gives_identical_lir_obj_and_image_bytes() {
    for c in e2e_cases() {
        let a = one_run(&c);
        let b = one_run(&c);
        assert_eq!(
            a.lir, b.lir,
            "e2e/{}: LIR@1 bytes differ between runs",
            c.name
        );
        assert_eq!(
            a.objs, b.objs,
            "e2e/{}: Obj@1 bytes differ between runs",
            c.name
        );
        assert!(
            a.elf == b.elf,
            "e2e/{}: image bytes differ between runs",
            c.name
        );
        assert_eq!(
            a.ann, b.ann,
            "e2e/{}: annotation bytes differ between runs",
            c.name
        );
    }
}
