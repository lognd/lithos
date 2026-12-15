//! A typed `fn` body lowered to `LIR@1` (N14-Q297, N14-L450): the interpreter returns the hand
//! vectors of the D16 review (`clarke_park`, `inv_park`, `svm` of `examples/bldc_esc`), computed
//! independently of this code in exact rational arithmetic (see the test names for the inputs).
#![allow(
    clippy::many_single_char_names,
    clippy::format_push_string,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)]

use std::collections::BTreeMap;

use quartzite_front::items::fnbody::{Opts, analyze};
use quartzite_front::items::fneval::eval_ir;
use quartzite_front::{FnIr, FnNode, FnOp, FnRound, IrParam};
use quartzite_lir::{
    AccessClass, AddressMap, Extent, InterpRun, LirMemory, RamMode, ScriptWorld, SpanPos, Symbol,
    TraceEnd, TraceEvent, interpret_in, parse_unit, verify_all,
};
use quartzite_mid::MidFailure;
use quartzite_mid::body::{FnInput, fn_unit};

const PRELUDE: &str = include_str!("../../../../examples/bldc_esc/firmware/prelude.qz");

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn lower_fn(name: &str) -> Result<(quartzite_lir::LirUnit, usize, usize), MidFailure> {
    let opts = Opts {
        inputs: None,
        kernel: None,
    };
    let run = analyze(PRELUDE, &opts)
        .into_iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no fn {name}"));
    let s = run.summary.unwrap_or_else(|| panic!("{name}: not built"));
    let (unit, f, space) = (
        sym(&format!("fn.{name}")),
        sym(&format!("fn.{name}.run")),
        sym("mem"),
    );
    let u = fn_unit(&FnInput {
        unit: &unit,
        context: &sym("main"),
        sym: &f,
        ir: &s.ir,
        space: (&space, 32),
        at: SpanPos::Generated(sym("fn")),
    })?;
    Ok((u, s.ir.params.len(), s.ir.results.len()))
}

/// Run `@fn.<name>.run(args)` in the interpreter through a driver and return the results.
fn call(name: &str, args: &[i64]) -> Vec<i32> {
    let lowered = lower_fn(name).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    run_unit(name, lowered, args)
}

fn run_unit(name: &str, lowered: (quartzite_lir::LirUnit, usize, usize), args: &[i64]) -> Vec<i32> {
    let (u, np, nr) = lowered;
    assert_eq!(np, args.len(), "{name}: parameter count");
    let mut t = String::from("lir 1\nunit drv context main\nspace mem bits 32 stack\n");
    t.push_str("fn @main() -> void {\n");
    t.push_str(&format!("slot s0 {} align 4\n", 4 * nr));
    t.push_str("b0():\n");
    let mut n = 0;
    let mut v = || {
        n += 1;
        format!("v{}", n - 1)
    };
    let sink = v();
    t.push_str(&format!("    {sink}: i32 = iconst 1207960596\n"));
    let base = v();
    t.push_str(&format!("    {base}: i32 = slot_addr s0\n"));
    let mut names = Vec::new();
    for a in args {
        let x = v();
        t.push_str(&format!("    {x}: i32 = iconst {a}\n"));
        names.push(x);
    }
    let all: Vec<_> = names.iter().chain([&base]).cloned().collect();
    t.push_str(&format!("    call @fn.{name}.run({})\n", all.join(", ")));
    for k in 0..nr {
        let (c, p, l) = (v(), v(), v());
        t.push_str(&format!("    {c}: i32 = iconst {}\n", 4 * k));
        t.push_str(&format!("    {p}: i32 = add.wrap {base}, {c}\n"));
        t.push_str(&format!("    {l}: i32 = load mem plain {p}\n"));
        t.push_str(&format!("    store mem mmio1 {sink}, {l}\n"));
    }
    t.push_str("    ret\n}\n");
    let lines = t.lines().filter(|l| l.starts_with("    ")).count();
    for i in 0..lines {
        t.push_str(&format!("span @main b0.{i} generated(drv)\n"));
    }
    let d = parse_unit(t.as_bytes()).unwrap_or_else(|e| panic!("driver: {e:?}\n{t}"));
    let units = [u, d];
    let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
    let mut symbols = BTreeMap::new();
    symbols.insert(sym("main"), 0x0800_0101);
    symbols.insert(sym(&format!("fn.{name}.run")), 0x0800_0201);
    let map = AddressMap {
        symbols,
        stack: Extent {
            lo: 0x2000_7000,
            hi: 0x2000_8000,
            load: None,
        },
        extents: BTreeMap::new(),
    };
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    let entry = sym("main");
    let run = InterpRun {
        build: &build,
        entry: &entry,
        args: &[],
        map: &map,
        ram: RamMode::Initialised,
        step_limit: 100_000,
    };
    let mut world = ScriptWorld::new(Vec::new(), Vec::new());
    let tr = interpret_in(&run, &mut mem, &mut world).expect("runs");
    assert!(matches!(tr.end, TraceEnd::Ret(None)), "{:?}", tr.end);
    tr.events
        .iter()
        .filter_map(|e| match e {
            TraceEvent::Access {
                class: AccessClass::Mmio1,
                store: true,
                value,
                ..
            } => Some(*value as u32 as i32),
            _ => None,
        })
        .collect()
}

#[test]
fn clarke_park_returns_the_d16_vectors() {
    assert_eq!(call("clarke_park", &[2048, -1024, 0]), [2048, 0]);
    assert_eq!(call("clarke_park", &[2048, 2048, 0]), [2048, 3547]);
    assert_eq!(call("clarke_park", &[1000, -500, 8192]), [707, -707]);
    assert_eq!(call("clarke_park", &[32767, 32767, 10923]), [32767, -3]);
}

#[test]
fn inv_park_returns_the_d16_vectors() {
    assert_eq!(call("inv_park", &[2048, 0, 16384]), [0, 2048]);
    assert_eq!(call("inv_park", &[-2048, 1024, 49152]), [1024, 2048]);
    assert_eq!(call("inv_park", &[24576, 24576, 8192]), [0, 32767]);
}

#[test]
fn svm_returns_the_d16_vectors() {
    assert_eq!(call("svm", &[0, 0]), [4096, 4096, 4096]);
    assert_eq!(call("svm", &[24576, 0]), [7168, 1024, 1024]);
    assert_eq!(call("svm", &[2048, 2048]), [4500, 4283, 3692]);
    assert_eq!(call("svm", &[-32768, 32767]), [-2365, 10557, 1098]);
}

/// The units of the e2e case `body_prelude` are this lowering, byte for byte; a difference prints the
/// lowering text to copy over the unit.
#[test]
fn the_e2e_fn_units_are_the_lowering() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../conformance/quartzite/_toolchain/e2e/body_prelude/units");
    for name in ["clarke_park", "inv_park", "svm"] {
        let opts = Opts {
            inputs: None,
            kernel: None,
        };
        let run = analyze(PRELUDE, &opts)
            .into_iter()
            .find(|r| r.name == name)
            .expect("fn");
        let s = run.summary.expect("built");
        let (unit, space) = (sym(name), sym("mem"));
        let u = fn_unit(&FnInput {
            unit: &unit,
            context: &sym("main"),
            sym: &unit,
            ir: &s.ir,
            space: (&space, 32),
            at: SpanPos::Generated(sym("fn")),
        })
        .expect("lowers");
        let text = quartzite_lir::print_unit(&u);
        let path = dir.join(format!("{name}.lir"));
        assert_eq!(
            std::fs::read(&path).unwrap_or_default(),
            text,
            "{name}: the blessed unit {} differs from the lowering; its text is\n{}",
            path.display(),
            String::from_utf8_lossy(&text)
        );
    }
}

/// A hand-built program: `params` intervals, then `nodes` (a `Param(k)` node per parameter first).
fn program(params: &[(i128, i128)], nodes: Vec<FnNode>, result: u32) -> FnIr {
    FnIr {
        nodes,
        params: params
            .iter()
            .enumerate()
            .map(|(k, (lo, hi))| IrParam {
                name: format!("p{k}"),
                angle: false,
                lo: *lo,
                hi: *hi,
            })
            .collect(),
        results: vec![result],
    }
}

fn lower_ir(name: &str, ir: &FnIr) -> Result<(quartzite_lir::LirUnit, usize, usize), MidFailure> {
    let (unit, f, space) = (
        sym(&format!("fn.{name}")),
        sym(&format!("fn.{name}.run")),
        sym("mem"),
    );
    let u = fn_unit(&FnInput {
        unit: &unit,
        context: &sym("main"),
        sym: &f,
        ir,
        space: (&space, 32),
        at: SpanPos::Generated(sym("fn")),
    })?;
    Ok((u, ir.params.len(), ir.results.len()))
}

fn no_kernel(_cos: bool, _angle: u16) -> i128 {
    0
}

fn round_div_ir(lo: i128, hi: i128, by: i128, mode: FnRound) -> FnIr {
    let q = (lo.div_euclid(by) - 1, hi.div_euclid(by) + 1);
    program(
        &[(lo, hi)],
        vec![
            FnNode {
                op: FnOp::Param(0),
                lo,
                hi,
            },
            FnNode {
                op: FnOp::RoundDiv { x: 0, by, mode },
                lo: q.0,
                hi: q.1,
            },
        ],
        1,
    )
}

/// `.round_even` of a one-word value by a divisor that is not a power of two (and by powers of two)
/// is the exact model's quotient: every tie goes to the even neighbour, at both signs.
#[test]
fn round_even_by_any_divisor_is_the_exact_quotient() {
    for by in [2_i128, 3, 4, 7, 10, 16, 4095, 65_535, 1 << 20] {
        let ir = round_div_ir(-(1 << 30), 1 << 30, by, FnRound::RoundEven);
        let mut xs: Vec<i128> = Vec::new();
        for k in [-3_i128, -2, -1, 0, 1, 2, 3] {
            // the ties and their neighbours around each multiple of the divisor
            for d in [-2_i128, -1, 0, 1, 2] {
                xs.push(k * by + by / 2 + d);
                xs.push(k * by + d);
            }
        }
        xs.extend([-(1 << 30), (1 << 30) - 1, (1 << 30) - by, -(1 << 30) + by]);
        for x in xs {
            let want = eval_ir(&ir, &[x], &no_kernel);
            let name = format!("rdiv{by}");
            let got = run_unit(&name, lower_ir(&name, &ir).expect("lowers"), &[x as i64]);
            assert_eq!(i128::from(got[0]), want[0], "{x} round_even {by}");
        }
    }
}

/// A two-word value narrowed by a power of two keeps `.round_even`; by another divisor it is
/// still refused by name (a divide of two words has no row).
#[test]
fn round_even_of_two_words_is_a_power_of_two_or_a_refusal() {
    let m = 1_i128 << 20;
    let prod = |by: i128| {
        let (lo, hi) = (-m * m, m * m);
        program(
            &[(-m, m), (-m, m)],
            vec![
                FnNode {
                    op: FnOp::Param(0),
                    lo: -m,
                    hi: m,
                },
                FnNode {
                    op: FnOp::Param(1),
                    lo: -m,
                    hi: m,
                },
                FnNode {
                    op: FnOp::Mul(0, 1),
                    lo,
                    hi,
                },
                FnNode {
                    op: FnOp::RoundDiv {
                        x: 2,
                        by,
                        mode: FnRound::RoundEven,
                    },
                    lo: lo / by - 1,
                    hi: hi / by + 1,
                },
            ],
            3,
        )
    };
    let ir = prod(1 << 12);
    for (a, b) in [
        (3, 1365),
        (-3, 1365),
        (1 << 19, 2049),
        (-(1 << 19), 2049),
        (5, 819),
    ] {
        let want = eval_ir(&ir, &[a, b], &no_kernel);
        let got = run_unit(
            "rd2w",
            lower_ir("rd2w", &ir).expect("lowers"),
            &[a as i64, b as i64],
        );
        assert_eq!(i128::from(got[0]), want[0], "{a} * {b}");
    }
    let Err(e) = lower_ir("rd3w", &prod(1 << 12 | 1)) else {
        panic!("a two-word divide by a non power of two lowered");
    };
    assert!(format!("{e:?}").contains("not a power of two"), "{e:?}");
}
