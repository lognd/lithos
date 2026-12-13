//! The reference interpreter (quartzite 29.5.1 LI1 to LI7; 29.5.7 Trace text, `case.toml`). Test plan
//! v0 rows 6 to 9.

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use quartzite_corpus::{self as corpus, Case, CaseKind, hex_bytes, hex_u64};
use quartzite_lir::{
    AccessClass, AddressMap, Extent, FactRow, ForeignCall, InterpError, InterpRun, LirTrace,
    LirUnit, LirValue, RamMode, ScriptWorld, SectionKind, Symbol, TraceEnd, TraceEvent, interpret,
    parse_unit, print_trace, verify_all,
};

fn hex(s: &str) -> u64 {
    hex_u64(s).unwrap_or_else(|e| panic!("corpus: {e}"))
}

fn section_kind(s: &str) -> SectionKind {
    match s {
        "vectors" => SectionKind::Vectors,
        "code" => SectionKind::Code,
        "rodata" => SectionKind::Rodata,
        "data" => SectionKind::Data,
        "bss" => SectionKind::Bss,
        "noinit" => SectionKind::Noinit,
        _ => panic!("corpus: `{s}` is not a section kind"),
    }
}

/// `[map]` of `case.toml` as the address map of LI1.
fn address_map(m: &corpus::MapToml) -> AddressMap {
    let symbols = m
        .symbols
        .iter()
        .map(|(k, v)| (Symbol::new(k.as_str()), hex(v)))
        .collect();
    let extents = m
        .extents
        .iter()
        .map(|(k, e)| {
            // `"<region>.<kind>"`; a region name may hold `.`, a kind word does not.
            let (region, kind) = k
                .rsplit_once('.')
                .unwrap_or_else(|| panic!("corpus: extent key `{k}` is not <region>.<kind>"));
            let ext = Extent {
                lo: hex(&e.lo),
                hi: hex(&e.hi),
                load: e.load.as_deref().map(hex),
            };
            ((Symbol::new(region), section_kind(kind)), ext)
        })
        .collect();
    AddressMap {
        symbols,
        stack: Extent {
            lo: hex(&m.stack.0),
            hi: hex(&m.stack.1),
            load: None,
        },
        extents,
    }
}

/// Run an `interp` case directory: parse, `verify_all`, `interpret` with its `case.toml` script.
fn run_dir(dir: &Path, label: &str) -> Result<LirTrace, InterpError> {
    let case = Case {
        kind: CaseKind::Interp,
        name: label.to_owned(),
        path: dir.to_path_buf(),
    };
    let units = common::parsed_units(&case);
    let foreign = common::foreign_syms(dir);
    let build_toml = corpus::read_build(dir).unwrap();
    let ct = corpus::read_case(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    let build = verify_all(&units, &foreign)
        .unwrap_or_else(|rs| panic!("{label}: the build does not verify: {rs:?}"));

    let entry = Symbol::new(ct.entry.as_str());
    let entry_fn = units
        .iter()
        .flat_map(|u| u.fns.iter())
        .find(|f| f.sym == entry)
        .unwrap_or_else(|| panic!("corpus: {label}: entry `{}` is no function", ct.entry));
    assert_eq!(
        ct.args.len(),
        entry_fn.params.len(),
        "corpus: {label}: args do not match the entry's parameters"
    );
    let args: Vec<LirValue> = entry_fn
        .params
        .iter()
        .zip(&ct.args)
        .map(|(p, a)| LirValue {
            ty: p.ty,
            bits: hex(a),
        })
        .collect();
    let map = address_map(&ct.map);
    let ram = match ct.ram.as_str() {
        "initialised" => RamMode::Initialised,
        "reset" => RamMode::Reset,
        other => panic!("corpus: ram `{other}`"),
    };
    let loads: Vec<u64> = ct.script.iter().map(|s| hex(s)).collect();
    let calls: Vec<ForeignCall> = ct
        .foreign
        .iter()
        .map(|f| {
            let decl = build_toml
                .foreign
                .iter()
                .find(|d| d.sym == f.sym)
                .unwrap_or_else(|| {
                    panic!("corpus: {label}: foreign `{}` not in build.toml", f.sym)
                });
            ForeignCall {
                result: match (&f.result, &decl.result) {
                    (Some(v), Some(t)) => Some(LirValue {
                        ty: common::ty(t),
                        bits: hex(v),
                    }),
                    (None, None) => None,
                    _ => panic!("corpus: {label}: foreign `{}` result disagrees", f.sym),
                },
                writes: f
                    .writes
                    .iter()
                    .map(|w| (hex(&w.addr), hex_bytes(&w.bytes).unwrap()))
                    .collect(),
            }
        })
        .collect();
    let mut world = ScriptWorld::new(loads, calls);
    let run = InterpRun {
        build: &build,
        entry: &entry,
        args: &args,
        map: &map,
        ram,
        step_limit: ct.step_limit,
    };
    interpret(&run, &mut world)
}

fn run_named(name: &str) -> (LirTrace, Vec<u8>) {
    let c = corpus::find(CaseKind::Interp, name)
        .unwrap_or_else(|| panic!("corpus: interp/{name} is missing"));
    let t = run_dir(&c.path, name).unwrap_or_else(|e| panic!("interp/{name}: {e:?}"));
    (t, corpus::read_trace(&c.path).unwrap())
}

/// Row 6 (LI1, LI2, LI4): the printed trace of every `interp` case equals its `trace.txt`, and the
/// corpus holds one case per end kind of LI2 (test plan v0 A1).
#[test]
fn interpreter_traces_match_the_corpus() {
    let cases = corpus::cases(CaseKind::Interp);
    assert!(
        cases.iter().any(|c| c.name == "skeleton"),
        "corpus: interp/skeleton is missing"
    );

    let mut ends = Vec::new();
    for c in &cases {
        let want = corpus::read_trace(&c.path).unwrap();
        let text = String::from_utf8(want.clone()).expect("corpus: trace.txt is not ASCII");
        let last = text.lines().last().unwrap_or_default().to_owned();
        let trace =
            run_dir(&c.path, &c.name).unwrap_or_else(|e| panic!("interp/{}: {e:?}", c.name));
        assert_eq!(
            String::from_utf8_lossy(&print_trace(&trace)),
            text,
            "interp/{}: trace differs",
            c.name
        );
        ends.push(last);
    }

    let needed = [
        "end ret",
        "end trap #",
        "end fact_violated(range ",
        "end fact_violated(bound ",
        "end fact_violated(slot_init)",
        "end fact_violated(ram_init)",
        "end fact_violated(access_outside_item)",
        "end script_end",
        "end step_limit",
    ];
    for n in needed {
        assert!(
            ends.iter().any(|e| e.starts_with(n)),
            "corpus: no interp case ends `{n}`"
        );
    }
}

/// Row 6, the skeleton of 29.5.7 by value: four scripted accesses, then `script_end`.
#[test]
fn interpreter_traces_match_the_corpus_skeleton_by_value() {
    let (t, want) = run_named("skeleton");
    let mem = Symbol::new("mem");
    let acc = |class, store, addr, value| TraceEvent::Access {
        class,
        store,
        space: mem.clone(),
        addr_bits: 32,
        addr,
        width: 32,
        value,
    };
    assert_eq!(
        t,
        LirTrace {
            events: vec![
                acc(AccessClass::Volatile, false, 0x4800_0410, 0),
                acc(AccessClass::Mmio1, true, 0x4800_0414, 1),
                acc(AccessClass::Volatile, false, 0x4800_0410, 1),
                acc(AccessClass::Mmio1, true, 0x4800_0414, 0),
            ],
            end: TraceEnd::ScriptEnd,
        }
    );
    assert_eq!(print_trace(&t), want);
}

/// Row 7 (LI3): a run that leaves a `range` row or exceeds a `bound` row stops with
/// `fact_violated(<row>)` naming that row.
#[test]
fn a_run_that_leaves_a_range_or_bound_is_fact_violated() {
    let f = Symbol::new("f");

    let (t, want) = run_named("fact_range");
    assert_eq!(
        t.end,
        TraceEnd::FactViolated(FactRow::Range {
            func: f.clone(),
            value: 1
        })
    );
    assert!(t.events.is_empty(), "{t:?}");
    assert_eq!(print_trace(&t), want);

    let (t, want) = run_named("fact_bound");
    assert_eq!(
        t.end,
        TraceEnd::FactViolated(FactRow::Bound {
            func: f.clone(),
            block: 1
        })
    );
    assert!(t.events.is_empty(), "{t:?}");
    assert_eq!(print_trace(&t), want);

    let (t, want) = run_named("fact_slot_init");
    assert_eq!(t.end, TraceEnd::FactViolated(FactRow::SlotInit));
    assert_eq!(print_trace(&t), want);
}

/// Row 8 (LI6): a `plain` access not wholly inside one `data` item or live slot is
/// `fact_violated(access_outside_item)`; a `volatile` access outside every item is scripted; a
/// `volatile` access inside an item reads the item's bytes and is a trace event.
#[test]
fn an_access_outside_an_item_is_fact_violated_li6() {
    let mem = Symbol::new("mem");

    let (t, want) = run_named("fact_access_outside_item");
    assert_eq!(
        t,
        LirTrace {
            events: vec![TraceEvent::Access {
                class: AccessClass::Volatile,
                store: false,
                space: mem.clone(),
                addr_bits: 32,
                addr: 0x4800_0410,
                width: 32,
                value: 5,
            }],
            end: TraceEnd::FactViolated(FactRow::AccessOutsideItem),
        }
    );
    assert_eq!(print_trace(&t), want);

    let (t, want) = run_named("end_ret");
    assert_eq!(
        t,
        LirTrace {
            events: vec![
                TraceEvent::MaskRaise { level: 3 },
                TraceEvent::Barrier,
                TraceEvent::MaskRestore,
                TraceEvent::Access {
                    class: AccessClass::Volatile,
                    store: false,
                    space: mem,
                    addr_bits: 32,
                    addr: 0x2000_0000,
                    width: 32,
                    value: 7,
                },
            ],
            end: TraceEnd::Ret(Some(LirValue {
                ty: quartzite_lir::LirTy::I32,
                bits: 42,
            })),
        }
    );
    assert_eq!(print_trace(&t), want);
}

/// A unit with one float operation; canonical and valid `LIR@1` (LV3), integer result.
const FLOAT_UNIT: &str = "lir 1
unit float_use context main
space mem bits 32
fn @f() -> i32 {
b0():
    v0: f32 = fconst 3f800000
    v1: f32 = fadd v0, v0
    v2: i32 = bitcast v1
    ret v2
}
span @f b0.0 float_use.qz:1:5
span @f b0.1 float_use.qz:2:5
span @f b0.2 float_use.qz:3:5
span @f b0.3 float_use.qz:4:5
";

/// The same float operation on a path the run never takes.
const FLOAT_UNREACHED_UNIT: &str = "lir 1
unit float_unreached context main
space mem bits 32
fn @f(v0: i1) -> i32 {
b0():
    br v0, b1(), b2()
b1():
    v1: f32 = fconst 3f800000
    v2: f32 = fadd v1, v1
    v3: i32 = bitcast v2
    ret v3
b2():
    v4: i32 = iconst 0
    ret v4
}
span @f b0.0 float_unreached.qz:1:5
span @f b1.0 float_unreached.qz:2:5
span @f b1.1 float_unreached.qz:3:5
span @f b1.2 float_unreached.qz:4:5
span @f b1.3 float_unreached.qz:5:5
span @f b2.0 float_unreached.qz:6:5
span @f b2.1 float_unreached.qz:7:5
";

fn float_run(text: &str, args: &[LirValue]) -> Result<LirTrace, InterpError> {
    let unit: LirUnit = parse_unit(text.as_bytes()).unwrap_or_else(|r| panic!("{r:?}"));
    let units = [unit];
    let build = verify_all(&units, &[]).unwrap_or_else(|rs| panic!("{rs:?}"));
    let entry = Symbol::new("f");
    let map = AddressMap {
        symbols: BTreeMap::from([(Symbol::new("f"), 0x0800_0001)]),
        stack: Extent {
            lo: 0x2001_fc00,
            hi: 0x2002_0000,
            load: None,
        },
        extents: BTreeMap::new(),
    };
    let run = InterpRun {
        build: &build,
        entry: &entry,
        args,
        map: &map,
        ram: RamMode::Initialised,
        step_limit: 1000,
    };
    interpret(&run, &mut ScriptWorld::new(Vec::new(), Vec::new()))
}

/// Row 9 (LI7): until stage S3 the interpreter refuses a unit that holds a float operation with
/// `unsupported(float)`, which is not a trace end: the case does not run.
#[test]
fn a_float_operation_is_unsupported_until_s3() {
    assert_eq!(
        float_run(FLOAT_UNIT, &[]),
        Err(InterpError::Unsupported("float"))
    );
    // "refuses a unit that holds a float operation": whether or not the run reaches it.
    let no = LirValue {
        ty: quartzite_lir::LirTy::I1,
        bits: 0,
    };
    assert_eq!(
        float_run(FLOAT_UNREACHED_UNIT, &[no]),
        Err(InterpError::Unsupported("float"))
    );
}

/// LI2: an address prints `bits / 4` digits of its space (decision N14-L410), whatever its value; a
/// 16-bit space prints four digits, a 32-bit space eight.
#[test]
fn trace_addresses_print_the_digits_of_their_space() {
    let acc = |addr_bits, addr| TraceEvent::Access {
        class: AccessClass::Mmio1,
        store: true,
        space: Symbol::new("data"),
        addr_bits,
        addr,
        width: 8,
        value: 0x2a,
    };
    let t = LirTrace {
        events: vec![
            acc(16, 0x0025),
            acc(32, 0x0025),
            TraceEvent::SpSet {
                addr: 0x08ff,
                addr_bits: 16,
            },
        ],
        end: TraceEnd::ScriptEnd,
    };
    assert_eq!(
        String::from_utf8(print_trace(&t)).expect("ASCII"),
        "access mmio1 store data 0x0025 8 0x2a\n\
         access mmio1 store data 0x00000025 8 0x2a\n\
         intrinsic sp_set 0x08ff\n\
         end script_end\n"
    );
}
