//! Ticket ~A1J3Q5W (F2): `std.control.pid` lowered inline in a task body (lithos 4.12, decision
//! N14-L459). The interpreter runs the task and its results are compared with a law evaluated in
//! exact rational arithmetic, written here independently of the lowering, on boundary vectors.
//!
//! The error of a call is the difference of two literal quantities, so that one body can hold a whole
//! sequence of calls over one `PidState` (each call reads the integrator the one before stored).
#![allow(
    clippy::many_single_char_names,
    clippy::format_push_string,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)]

use std::collections::BTreeMap;

use quartzite_front::{
    AggState, ConstItem, ConstVal, DeclTy, Num, Param, ParamTy, Rich, RichTy, Stmt, Task, Ty,
};
use quartzite_lir::{
    AccessClass, AddressMap, DataKind, Extent, Init, InterpRun, LirData, LirMemory, LirUnit, Place,
    RamMode, ScriptWorld, Symbol, TraceEnd, TraceEvent, interpret_in, parse_unit, verify_all,
};
use quartzite_mid::body::{BodyInput, body_symbol, entry_symbol, task_unit};
use quartzite_mid::{MidDefect, MidFailure};
use regolith_diag::Span;
use regolith_num::Exact;

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn span() -> Span {
    Span {
        file: "esc.qz".to_owned(),
        line: 30,
        col: 1,
        end_line: 30,
        end_col: 40,
    }
}

fn q(unit: &str) -> DeclTy {
    DeclTy::Quantity {
        unit: sym(unit),
        repr: Ty::Num(Num {
            lo: -32768,
            hi: 32767,
            frac: 11,
            dec: 0,
        }),
    }
}

/// `pct<u16>`: one count is 1/100 of a percent.
fn pct(unit: &str) -> DeclTy {
    DeclTy::Quantity {
        unit: sym(unit),
        repr: Ty::Num(Num {
            lo: 0,
            hi: 65535,
            frac: 0,
            dec: 2,
        }),
    }
}

fn ratio(n: i64, d: i64) -> Exact {
    Exact::ratio(n, d).expect("a ratio")
}

fn quantity(n: i64, d: i64, unit: &str) -> ConstVal {
    ConstVal::Quantity {
        value: ratio(n, d),
        unit: sym(unit),
    }
}

fn named(name: &str, v: ConstVal) -> (Option<Symbol>, ConstVal) {
    (Some(sym(name)), v)
}

/// How the anti-windup of the configuration is written.
#[derive(Clone)]
enum Aw {
    BackCalc,
    Clamp,
}

/// The `PidCfg` of the ESC's `cfg_d`, with the part a test varies.
#[derive(Clone)]
struct Cfg {
    ki: ConstVal,
    kd: ConstVal,
    filter: &'static str,
    aw: Aw,
    evaluated: bool,
    /// `true` writes the `Q` (resp. `U`) of the configuration as `pct<u16>` instead of binary fixed.
    q_pct: bool,
    u_pct: bool,
}

impl Cfg {
    fn esc() -> Cfg {
        Cfg {
            ki: quantity(1200, 1, "V/(A*s)"),
            kd: quantity(0, 1, "V*s/A"),
            filter: "identity",
            aw: Aw::BackCalc,
            evaluated: true,
            q_pct: false,
            u_pct: false,
        }
    }

    fn item(&self) -> ConstItem {
        let aw = match self.aw {
            Aw::BackCalc => ConstVal::Call {
                name: sym("back_calc"),
                args: vec![(None, quantity(1, 2, "Hz"))],
            },
            Aw::Clamp => ConstVal::Variant(sym("clamp")),
        };
        let value = ConstVal::Call {
            name: sym("PidCfg"),
            args: vec![
                named("kp", quantity(4, 5, "V/A")),
                named("ki", self.ki.clone()),
                named("kd", self.kd.clone()),
                named("d_filter", ConstVal::Variant(sym(self.filter))),
                named("aw", aw),
                named(
                    "limits",
                    ConstVal::Range {
                        lo: Box::new(quantity(-12, 1, "V")),
                        hi: Box::new(quantity(12, 1, "V")),
                        inclusive: true,
                    },
                ),
            ],
        };
        ConstItem {
            name: sym("cfg_d"),
            ty: Some(DeclTy::Named {
                name: sym("PidCfg"),
                args: vec![
                    if self.q_pct { pct("A") } else { q("A") },
                    if self.u_pct { pct("V") } else { q("V") },
                ],
            }),
            value: self.evaluated.then_some(value),
            span: span(),
        }
    }
}

/// `let r<k> = std.control.pid(<plus> - <minus>, cfg_d, &st, sat [, r: ..]);` for each step.
fn task(steps: &[(i64, i64)], extra_arg: bool, saturating: bool) -> Task {
    let lit = |m: i64| Rich::Quantity {
        value: ratio(m, 2048),
        unit: sym("A"),
    };
    let body = steps
        .iter()
        .enumerate()
        .map(|(k, (plus, minus))| {
            let mut args = vec![
                Rich::Bin {
                    op: sym("-"),
                    l: Box::new(lit(*plus)),
                    r: Box::new(lit(*minus)),
                },
                Rich::Bound(sym("cfg_d")),
                Rich::Ref(sym("st")),
                Rich::Sat { param: 0 },
            ];
            if extra_arg {
                args.push(lit(0));
            }
            Stmt::Bind {
                name: sym(&format!("r{k}")),
                ty: RichTy::Value,
                value: Rich::Call {
                    callee: sym("std.control.pid"),
                    args,
                },
                span: span(),
            }
        })
        .collect();
    Task {
        name: sym("pidt"),
        params: vec![Param {
            name: sym("sat"),
            ty: if saturating {
                ParamTy::Saturating(sym("Pwm3"))
            } else {
                ParamTy::Pwm
            },
            span: span(),
        }],
        aggregates: vec![AggState {
            name: sym("st"),
            ty: DeclTy::Named {
                name: sym("PidState"),
                args: vec![q("V")],
            },
            span: span(),
        }],
        states: Vec::new(),
        locals: Vec::new(),
        body,
        span: span(),
    }
}

fn lower(
    task: &Task,
    cfg: &Cfg,
    period: Option<&Exact>,
    consts: &[ConstItem],
) -> Result<LirUnit, MidFailure> {
    let unit = sym("ctx.pidt");
    let space = sym("data");
    let own = [cfg.item()];
    task_unit(&BodyInput {
        unit: &unit,
        task,
        outputs: &[],
        pwms: &[],
        sensors: &[],
        fns: &[],
        counts: &[],
        latest_binds: &[],
        consts: if consts.is_empty() { &own } else { consts },
        space: (&space, 32),
        period_s: period,
    })
}

fn refusal(r: Result<LirUnit, MidFailure>) -> String {
    match r {
        Err(MidFailure::Defect(MidDefect::Unsupported(w))) => w,
        other => panic!(
            "expected an Unsupported refusal, got {:?}",
            other.map(|_| ())
        ),
    }
}

fn esc_period() -> Exact {
    ratio(1, 20000)
}

// ---- the oracle: exact rationals, no relation to the lowering ----

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct R {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn r(n: i128, d: i128) -> R {
    let g = gcd(n, d).max(1);
    let s = if d < 0 { -1 } else { 1 };
    R {
        n: s * n / g,
        d: s * d / g,
    }
}

impl R {
    fn add(self, o: R) -> R {
        r(self.n * o.d + o.n * self.d, self.d * o.d)
    }
    fn sub(self, o: R) -> R {
        r(self.n * o.d - o.n * self.d, self.d * o.d)
    }
    fn mul(self, o: R) -> R {
        r(self.n * o.n, self.d * o.d)
    }
    fn lt(self, o: R) -> bool {
        self.n * o.d < o.n * self.d
    }
    fn sign(self) -> i32 {
        self.n.signum() as i32
    }
    /// To the nearest integer, a tie to the even one.
    fn round_even(self) -> i128 {
        let (q, rem) = (self.n.div_euclid(self.d), self.n.rem_euclid(self.d));
        match (2 * rem).cmp(&self.d) {
            std::cmp::Ordering::Less => q,
            std::cmp::Ordering::Greater => q + 1,
            std::cmp::Ordering::Equal => q + (q & 1),
        }
    }
}

fn clamp(x: R, lo: R, hi: R) -> R {
    if x.lt(lo) {
        lo
    } else if hi.lt(x) {
        hi
    } else {
        x
    }
}

/// The law of 4.12 for the ESC constants over values in amperes and volts (mantissa / 2048):
/// kp = 4/5, ki*ts = 1200 / 20000, kb*ts = 1/40000, limits +-12 V. Returns the result mantissas, the
/// integrator mantissa and the previous error mantissa.
fn oracle(steps: &[(i64, i64)], face: (bool, bool), aw: &Aw) -> (Vec<i128>, i128, i128) {
    oracle_from(0, steps, face, aw)
}

/// `oracle` from the stored integrator mantissa `i0` (the state item of the first call).
fn oracle_from(
    i0: i128,
    steps: &[(i64, i64)],
    face: (bool, bool),
    aw: &Aw,
) -> (Vec<i128>, i128, i128) {
    let scale = r(2048, 1);
    let (gain_p, step_i, step_b) = (r(4, 5), r(1200, 20000), r(1, 40000));
    let (lo, hi) = (r(-12, 1), r(12, 1));
    let mut i_m: i128 = i0;
    let mut out = Vec::new();
    let mut e_m: i128 = 0;
    for (plus, minus) in steps {
        e_m = i128::from(*plus - *minus);
        let e = r(e_m, 2048);
        let iv = r(i_m, 2048);
        let u_raw = gain_p.mul(e).add(iv);
        let u = clamp(u_raw, lo, hi);
        out.push(u.mul(scale).round_even());
        let mut di = step_i.mul(e);
        if matches!(aw, Aw::BackCalc) {
            di = di.add(step_b.mul(u.sub(u_raw)));
        }
        // 4.12 step 7, N14-L601: one bool holds its direction; both hold unless di * i < 0,
        // tested on the stored i before the update
        let against = (di.sign() > 0 && iv.sign() < 0) || (di.sign() < 0 && iv.sign() > 0);
        let held = match face {
            (true, true) => !against,
            (true, false) => di.sign() > 0,
            (false, true) => di.sign() < 0,
            (false, false) => false,
        };
        if held {
            di = r(0, 1);
        }
        let next = iv.add(di);
        let next = match aw {
            Aw::BackCalc => next,
            Aw::Clamp => clamp(next, lo, hi),
        };
        i_m = next.mul(scale).round_even().clamp(-32768, 32767);
    }
    (out, i_m, e_m)
}

// ---- the interpreter ----

/// What a run adds to the task unit: items of data and a unit of stub functions (ticket ~55ZFQ0T).
#[derive(Default)]
struct Extra {
    data: Vec<LirData>,
    stubs: Option<String>,
    /// the state item of the call (`i`, `e_d_prev`) before the first step; 8 bytes
    start: Option<(i32, i32)>,
}

/// Seeds the data items of a run: the extra data, the saturation face and the start state.
fn seed_data(unit: &mut LirUnit, face: (bool, bool), extra: &Extra) {
    unit.data.extend(extra.data.iter().cloned());
    for (name, on) in [("pos", face.0), ("neg", face.1)] {
        let s = sym(&format!("ctx.pidt.sat.sat.{name}"));
        let item = unit.data.iter_mut().find(|d| d.sym == s);
        if let (Some(d), true) = (item, on) {
            d.kind = DataKind::Data;
            d.init = vec![Init::Bytes(vec![1])];
        }
    }
    if let Some((i0, e0)) = extra.start {
        let s = sym("ctx.pidt.state.st");
        let d = unit
            .data
            .iter_mut()
            .find(|d| d.sym == s)
            .expect("the state item");
        d.kind = DataKind::Data;
        let mut b = i0.to_le_bytes().to_vec();
        b.extend(e0.to_le_bytes());
        d.init = vec![Init::Bytes(b)];
    }
}

fn execute_with(
    mut unit: LirUnit,
    dump: &[(String, u64)],
    face: (bool, bool),
    extra: &Extra,
) -> Vec<i32> {
    seed_data(&mut unit, face, extra);
    let mut t = String::from("lir 1\nunit drv context ctx.pidt\nspace data bits 32\n");
    t.push_str("fn @main() -> void {\nb0():\n");
    t.push_str("    v0: i32 = iconst 1207960596\n    call @ctx.pidt.entry()\n");
    for (k, (s, off)) in dump.iter().enumerate() {
        let (a, l) = (1 + 2 * k, 2 + 2 * k);
        if *off == 0 {
            t.push_str(&format!("    v{a}: i32 = addr @{s}\n"));
        } else {
            t.push_str(&format!("    v{a}: i32 = addr @{s} + {off}\n"));
        }
        t.push_str(&format!("    v{l}: i32 = load data plain v{a}\n"));
        t.push_str(&format!("    store data mmio1 v0, v{l}\n"));
    }
    t.push_str("    ret\n}\n");
    let lines = t.lines().filter(|l| l.starts_with("    ")).count();
    for i in 0..lines {
        t.push_str(&format!("span @main b0.{i} generated(drv)\n"));
    }
    let d = parse_unit(t.as_bytes()).unwrap_or_else(|e| panic!("driver: {e:?}\n{t}"));
    let mut symbols = BTreeMap::new();
    symbols.insert(sym("main"), 0x0800_0101);
    symbols.insert(entry_symbol(&sym("ctx.pidt")), 0x0800_0201);
    symbols.insert(body_symbol(&sym("ctx.pidt")), 0x0800_0301);
    for (k, item) in unit.data.iter().enumerate() {
        symbols.insert(item.sym.clone(), 0x2000_0000 + 16 * k as u64);
    }
    let mut units = vec![unit, d];
    if let Some(text) = &extra.stubs {
        let s = parse_unit(text.as_bytes()).unwrap_or_else(|e| panic!("stubs: {e:?}\n{text}"));
        for (k, f) in s.fns.iter().enumerate() {
            symbols.insert(f.sym.clone(), 0x0800_0501 + 0x100 * k as u64);
        }
        units.push(s);
    }
    let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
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
        step_limit: 200_000,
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

/// Lower, run and compare with the oracle.
fn check(steps: &[(i64, i64)], face: (bool, bool), cfg: &Cfg) {
    check_from(0, steps, face, cfg);
}

/// `check` from the stored integrator `i0`; the run and the oracle both start there.
fn check_from(i0: i32, steps: &[(i64, i64)], face: (bool, bool), cfg: &Cfg) {
    run_from(i0, steps, face, cfg);
}

/// Lowers and runs; returns the result mantissas, the final `i` and the final `e_d_prev`, and
/// asserts them equal to the oracle.
fn run_from(i0: i32, steps: &[(i64, i64)], face: (bool, bool), cfg: &Cfg) -> Vec<i128> {
    let t = task(steps, false, true);
    let u = lower(&t, cfg, Some(&esc_period()), &[]).unwrap_or_else(|e| panic!("{e:?}"));
    let mut dump: Vec<(String, u64)> = (0..steps.len())
        .map(|k| (format!("ctx.pidt.pid.r{k}"), 0))
        .collect();
    dump.push(("ctx.pidt.state.st".to_owned(), 0));
    dump.push(("ctx.pidt.state.st".to_owned(), 4));
    let extra = Extra {
        start: (i0 != 0).then_some((i0, 0)),
        ..Extra::default()
    };
    let got = execute_with(u, &dump, face, &extra);
    let (res, i_m, e_m) = oracle_from(i128::from(i0), steps, face, &cfg.aw);
    let want: Vec<i128> = res.into_iter().chain([i_m, e_m]).collect();
    let got: Vec<i128> = got.into_iter().map(i128::from).collect();
    assert_eq!(got, want, "i0 {i0} steps {steps:?} face {face:?}");
    got
}

/// e = plus - minus; the pair `(m, 0)` is the error `m`, and `(32767, -32768)` is 65535.
fn errors(es: &[i64]) -> Vec<(i64, i64)> {
    es.iter()
        .map(|e| {
            if *e > 32767 {
                (32767, 32767 - *e)
            } else if *e < -32768 {
                (-32768, -32768 - *e)
            } else {
                (*e, 0)
            }
        })
        .collect()
}

#[test]
fn the_first_call_from_zero_state_is_the_proportional_term() {
    // u = round_even(4/5 e): e = 1000 gives 800, e = 3 gives round_even(2.4) = 2, e = 1 gives 1.
    check(&errors(&[1000]), (false, false), &Cfg::esc());
    check(&errors(&[3]), (false, false), &Cfg::esc());
    check(&errors(&[1]), (false, false), &Cfg::esc());
    check(&errors(&[0]), (false, false), &Cfg::esc());
}

#[test]
fn the_integrator_accumulates_over_consecutive_calls_with_ties_to_even() {
    // ki ts e = 0.06 e: 25 gives 1.5 (to 2), -25 gives -1.5 (to -2), 75 gives 4.5 (to 4).
    let steps = errors(&[25, -25, 75, 125, -75, 1, -1, 2, 0, 0, 100, 100, 100]);
    check(&steps, (false, false), &Cfg::esc());
    for e in [25, -25, 75, -75, 125, 175, 7, -7] {
        check(&errors(&[e]), (false, false), &Cfg::esc());
    }
}

#[test]
fn the_extreme_errors_saturate_the_output_and_the_integrator() {
    // e = +-65535 (the widest difference of two i16 values): u sits at the limit, the integrator
    // runs to the end of the U range under back_calc, and the back-calculation term is exact.
    let big = errors(&[
        65535, 65535, 65535, 65535, -65535, -65535, -65535, 65535, -65535,
    ]);
    check(&big, (false, false), &Cfg::esc());
}

#[test]
fn the_mixed_and_limit_adjacent_errors_equal_the_oracle() {
    let mixed = errors(&[40000, -40000, 30000, 29000, -29000, 32767, -32768, 12345, 1]);
    check(&mixed, (false, false), &Cfg::esc());
    // an error just either side of the output limit: 4/5 e = 12 V = 24576 mantissas at e = 30720
    check(
        &errors(&[30719, 30720, 30721, -30719, -30720, -30721]),
        (false, false),
        &Cfg::esc(),
    );
}

#[test]
fn the_clamp_kind_bounds_the_integrator_to_the_limits() {
    let cfg = Cfg {
        aw: Aw::Clamp,
        ..Cfg::esc()
    };
    check(
        &errors(&[65535, 65535, 65535, 65535, -65535, -65535, 20000, 1, -1]),
        (false, false),
        &cfg,
    );
    check(&errors(&[25, -25, 75, 1000]), (false, false), &cfg);
}

// Note: from the zero state of `check`, `i = 0` holds every step with both bools set under either
// rule (di * 0 >= 0), so this test cannot tell the old both-set rule from N14-L601; the test
// `error_reversal_with_both_bools_set_follows_the_hold_of_step_7` below does.
#[test]
fn a_saturated_face_holds_the_integrator_in_that_direction_only() {
    let es = errors(&[1000, -1000, 25, -25, 0, 65535, -65535, 3]);
    for face in [(true, false), (false, true), (true, true)] {
        check(&es, face, &Cfg::esc());
        check(
            &es,
            face,
            &Cfg {
                aw: Aw::Clamp,
                ..Cfg::esc()
            },
        );
    }
}

#[test]
fn the_face_is_two_zero_bytes_of_bss_per_saturating_parameter() {
    let u = lower(
        &task(&errors(&[1]), false, true),
        &Cfg::esc(),
        Some(&esc_period()),
        &[],
    )
    .expect("lowers");
    for n in ["pos", "neg"] {
        let d = u
            .data
            .iter()
            .find(|d| d.sym == sym(&format!("ctx.pidt.sat.sat.{n}")))
            .unwrap_or_else(|| panic!("no face item {n}"));
        assert_eq!(d.kind, DataKind::Bss);
        assert_eq!(d.init, vec![Init::Zero(1)]);
    }
    // the result of a call is a word of its own
    let r0 = u
        .data
        .iter()
        .find(|d| d.sym == sym("ctx.pidt.pid.r0"))
        .expect("result item");
    assert_eq!(r0.init, vec![Init::Zero(4)]);
}

#[test]
fn a_call_without_a_run_period_is_refused_by_name() {
    let w = refusal(lower(
        &task(&errors(&[1]), false, true),
        &Cfg::esc(),
        None,
        &[],
    ));
    assert!(w.contains("std.control.pid") && w.contains("period"), "{w}");
}

#[test]
fn a_nonzero_kd_is_refused_by_name() {
    let cfg = Cfg {
        kd: quantity(1, 1000, "V*s/A"),
        ..Cfg::esc()
    };
    let w = refusal(lower(
        &task(&errors(&[1]), false, true),
        &cfg,
        Some(&esc_period()),
        &[],
    ));
    assert!(w.contains("kd"), "{w}");
}

#[test]
fn a_filter_other_than_identity_is_refused_by_name() {
    let cfg = Cfg {
        filter: "lowpass",
        ..Cfg::esc()
    };
    let w = refusal(lower(
        &task(&errors(&[1]), false, true),
        &cfg,
        Some(&esc_period()),
        &[],
    ));
    assert!(w.contains("d_filter") && w.contains("lowpass"), "{w}");
}

#[test]
fn an_r_argument_is_refused_by_name() {
    let w = refusal(lower(
        &task(&errors(&[1]), true, true),
        &Cfg::esc(),
        Some(&esc_period()),
        &[],
    ));
    assert!(w.contains("r:"), "{w}");
}

#[test]
fn an_unevaluated_configuration_is_refused_by_name() {
    let cfg = Cfg {
        evaluated: false,
        ..Cfg::esc()
    };
    let w = refusal(lower(
        &task(&errors(&[1]), false, true),
        &cfg,
        Some(&esc_period()),
        &[],
    ));
    assert!(w.contains("cfg_d"), "{w}");
}

#[test]
fn a_face_that_is_no_saturating_parameter_is_refused_by_name() {
    let w = refusal(lower(
        &task(&errors(&[1]), false, false),
        &Cfg::esc(),
        Some(&esc_period()),
        &[],
    ));
    assert!(w.contains("Saturating"), "{w}");
}

#[test]
fn an_intermediate_that_needs_two_words_is_refused_by_name() {
    // ki = 1.2e6 V/(A*s): ki ts = 60 per 1/2048 of error, and 60 * 200000 * 65535 is far above 2^31.
    let cfg = Cfg {
        ki: quantity(1_200_000, 1, "V/(A*s)"),
        ..Cfg::esc()
    };
    let w = refusal(lower(
        &task(&errors(&[1]), false, true),
        &cfg,
        Some(&esc_period()),
        &[],
    ));
    assert!(w.contains("32-bit") && w.contains("std.control.pid"), "{w}");
}

// ---- ticket ~55ZFQ0T (E3): fields of a held reference and of a call result as the error ----

mod fields {
    use super::*;
    use quartzite_mid::body::{FieldBind, FnBind, LatestBind, fn_symbol};

    fn bind_field(name: &str, offset: u32, bytes: u8, frac: u8) -> FieldBind {
        FieldBind {
            name: sym(name),
            offset,
            bytes,
            unit: Some(sym("A")),
            frac,
            dec: 0,
            lo: -(1 << (8 * u32::from(bytes) - 1)),
            hi: (1 << (8 * u32::from(bytes) - 1)) - 1,
        }
    }

    /// `DqRef { id, iq }`: two `A<fixed<i16, frac: 11>>` in one word.
    fn dq_ref() -> LatestBind {
        LatestBind {
            param: 1,
            object: sym("refs"),
            sym: sym("@rt.shared.refs"),
            bytes: 4,
            fields: vec![bind_field("id", 0, 2, 11), bind_field("iq", 2, 2, 11)],
            preempted: false,
            raise: quartzite_mid::body::Raise::Unneeded,
            cost: quartzite_mid::body::Cost::none(),
        }
    }

    /// `Dq { d, q }` as `fn park() -> Dq<A<fixed<i16, frac: 11>>>`: two result words.
    fn park() -> FnBind {
        FnBind {
            name: sym("park"),
            sym: fn_symbol(&sym("park")),
            params: Ok(Vec::new()),
            shapes: Ok(Vec::new()),
            results: 2,
            fields: vec![bind_field("d", 0, 4, 11), bind_field("q", 4, 4, 11)],
        }
    }

    fn field(of: &str, name: &str) -> Rich {
        Rich::Field {
            of: Box::new(Rich::Bound(sym(of))),
            name: sym(name),
        }
    }

    fn lit(m: i64) -> Rich {
        Rich::Quantity {
            value: ratio(m, 2048),
            unit: sym("A"),
        }
    }

    /// The task: the held reference `rf` (parameter 1) and the call result `i = park()`, then one
    /// `pid` call per error argument over one state.
    fn task_of(errors: Vec<Rich>) -> Task {
        let mut t = task(&[], false, true);
        t.params.push(Param {
            name: sym("r"),
            ty: ParamTy::Latest(sym("DqRef")),
            span: span(),
        });
        let bind = |name: &str, value: Rich| Stmt::Bind {
            name: sym(name),
            ty: RichTy::Value,
            value,
            span: span(),
        };
        t.body
            .push(bind("rf", Rich::OrReturn(Box::new(Rich::Get { param: 1 }))));
        t.body.push(bind(
            "i",
            Rich::Call {
                callee: sym("park"),
                args: Vec::new(),
            },
        ));
        for (k, e) in errors.into_iter().enumerate() {
            t.body.push(bind(
                &format!("r{k}"),
                Rich::Call {
                    callee: sym("std.control.pid"),
                    args: vec![
                        e,
                        Rich::Bound(sym("cfg_d")),
                        Rich::Ref(sym("st")),
                        Rich::Sat { param: 0 },
                    ],
                },
            ));
        }
        t
    }

    fn lower_fields(
        t: &Task,
        latest: &[LatestBind],
        fns: &[FnBind],
    ) -> Result<LirUnit, MidFailure> {
        let (unit, space, own) = (sym("ctx.pidt"), sym("data"), [Cfg::esc().item()]);
        let p = esc_period();
        task_unit(&BodyInput {
            unit: &unit,
            task: t,
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns,
            counts: &[],
            latest_binds: latest,
            consts: &own,
            space: (&space, 32),
            period_s: Some(&p),
        })
    }

    /// The shared object holds `id` and `iq`; the stub of `park` stores `d` and `q`.
    fn extra(id: i16, iq: i16, d: i32, q: i32) -> Extra {
        let word = (u32::from(iq.cast_unsigned()) << 16) | u32::from(id.cast_unsigned());
        let shared = LirData {
            sym: sym("@rt.shared.refs"),
            space: sym("data"),
            kind: DataKind::Data,
            place: Place::Default,
            vectors: false,
            align: 4,
            init: vec![Init::Bytes(word.to_le_bytes().to_vec())],
        };
        let stub = format!(
            "lir 1\nunit stubs context ctx.pidt\nspace data bits 32\nfn @fn.park.run(v0: i32) -> void {{\nb0():\n    \
             v1: i32 = iconst {d}\n    store data plain v0, v1\n    v2: i32 = iconst 4\n    \
             v3: i32 = add.wrap v0, v2\n    v4: i32 = iconst {q}\n    store data plain v3, v4\n    ret\n}}\n"
        );
        let spans: String = ["0", "1", "2", "3", "4", "5", "6"]
            .iter()
            .map(|i| ["span @fn.park.run b0.", i, " generated(stub)\n"].concat())
            .collect();
        Extra {
            data: vec![shared],
            stubs: Some(stub + &spans),
            start: None,
        }
    }

    /// Runs the task and compares the calls with the oracle over `steps` (plus, minus) mantissas.
    fn run(errors: Vec<Rich>, ex: &Extra, steps: &[(i64, i64)]) {
        let t = task_of(errors);
        let u = lower_fields(&t, &[dq_ref()], &[park()]).unwrap_or_else(|e| panic!("{e:?}"));
        let mut dump: Vec<(String, u64)> = (0..steps.len())
            .map(|k| (format!("ctx.pidt.pid.r{k}"), 0))
            .collect();
        dump.push(("ctx.pidt.state.st".to_owned(), 0));
        dump.push(("ctx.pidt.state.st".to_owned(), 4));
        let got: Vec<i128> = execute_with(u, &dump, (false, false), ex)
            .into_iter()
            .map(i128::from)
            .collect();
        let (res, i_m, e_m) = oracle(steps, (false, false), &Aw::BackCalc);
        let want: Vec<i128> = res.into_iter().chain([i_m, e_m]).collect();
        assert_eq!(got, want, "steps {steps:?}");
    }

    #[test]
    fn a_field_of_a_held_reference_is_cut_from_the_word_and_sign_extended() {
        for (id, iq) in [
            (1000, -1234),
            (-1234, 1000),
            (i16::MIN, i16::MAX),
            (i16::MAX, i16::MIN),
            (-1, -1),
            (0, 0),
        ] {
            let steps = [(i64::from(id), 7), (i64::from(iq), 0)];
            let errors = vec![
                Rich::Bin {
                    op: sym("-"),
                    l: Box::new(field("rf", "id")),
                    r: Box::new(lit(7)),
                },
                field("rf", "iq"),
            ];
            run(errors, &extra(id, iq, 0, 0), &steps);
        }
    }

    #[test]
    fn a_field_of_a_call_result_is_loaded_from_its_result_block() {
        for (d, q) in [(-300, 2047), (32767, -32768), (-32768, 0), (0, -1)] {
            let steps = [(5, i64::from(d)), (i64::from(q), 0)];
            let errors = vec![
                Rich::Bin {
                    op: sym("-"),
                    l: Box::new(lit(5)),
                    r: Box::new(field("i", "d")),
                },
                field("i", "q"),
            ];
            run(errors, &extra(0, 0, d, q), &steps);
        }
    }

    #[test]
    fn the_fields_of_one_error_come_from_both_sources() {
        let e = Rich::Bin {
            op: sym("-"),
            l: Box::new(field("rf", "id")),
            r: Box::new(field("i", "d")),
        };
        run(vec![e], &extra(900, 0, -250, 0), &[(900, -250)]);
    }

    /// A field at another scale is converted exactly: a finer one rounds ties to even, a coarser
    /// one is exact and saturates at the range of `Q`.
    #[test]
    fn a_field_of_another_scale_is_converted_exactly_and_saturated() {
        let lowered = |frac: u8| {
            let mut l = dq_ref();
            l.fields = vec![bind_field("id", 0, 2, frac)];
            let t = task_of(vec![field("rf", "id")]);
            lower_fields(&t, &[l], &[park()])
        };
        let dump = [
            ("ctx.pidt.pid.r0".to_owned(), 0),
            ("ctx.pidt.state.st".to_owned(), 4),
        ];
        // 13 fraction bits: m / 4 to the nearest, ties to even
        for (m, want) in [
            (7i16, 2),
            (6, 2),
            (5, 1),
            (-6, -2),
            (-7, -2),
            (2, 0),
            (-2, 0),
            (32767, 8192),
        ] {
            let u = lowered(13).unwrap_or_else(|e| panic!("{e:?}"));
            let got = execute_with(u, &dump, (false, false), &extra(m, 0, 0, 0));
            assert_eq!(i64::from(got[1]), want, "m {m} at 13 bits");
        }
        // 9 fraction bits: 4 m, saturated at the 16-bit range of Q
        for (m, want) in [
            (7i16, 28),
            (-7, -28),
            (8191, 32764),
            (8192, 32767),
            (-8192, -32768),
            (-9000, -32768),
        ] {
            let u = lowered(9).unwrap_or_else(|e| panic!("{e:?}"));
            let got = execute_with(u, &dump, (false, false), &extra(m, 0, 0, 0));
            assert_eq!(i64::from(got[1]), want, "m {m} at 9 bits");
        }
    }

    fn refused(t: &Task, latest: &[LatestBind], fns: &[FnBind]) -> String {
        refusal(lower_fields(t, latest, fns))
    }

    #[test]
    fn a_field_that_cannot_be_read_is_refused_by_name() {
        let call = |e: Rich| task_of(vec![e]);
        let w = refused(&call(field("rf", "zz")), &[dq_ref()], &[park()]);
        assert!(w.contains("no field `zz`") && w.contains("`rf`"), "{w}");
        let w = refused(&call(field("i", "zz")), &[dq_ref()], &[park()]);
        assert!(w.contains("no field `zz`") && w.contains("`i`"), "{w}");
        let w = refused(&call(field("nobody", "d")), &[dq_ref()], &[park()]);
        assert!(
            w.contains("`nobody`") && w.contains("held reference or call result"),
            "{w}"
        );
        // a view bound to no layout (no fields) and a call of a fn with no readable result
        let mut bare = dq_ref();
        bare.fields.clear();
        let w = refused(&call(field("rf", "id")), &[bare], &[park()]);
        assert!(w.contains("no field `id`"), "{w}");
        let mut other = park();
        other.fields.clear();
        let w = refused(&call(field("i", "d")), &[dq_ref()], &[other]);
        assert!(w.contains("no field `d`"), "{w}");
    }

    #[test]
    fn a_field_of_another_unit_is_refused_by_name() {
        let mut l = dq_ref();
        l.fields[0].unit = Some(sym("V"));
        let w = refused(&task_of(vec![field("rf", "id")]), &[l], &[park()]);
        assert!(
            w.contains("`id`") && w.contains("unit `V`") && w.contains("unit `A`"),
            "{w}"
        );
    }

    #[test]
    fn a_plain_number_field_is_refused_where_a_quantity_is_wanted() {
        let mut l = dq_ref();
        l.fields[0].unit = None;
        let w = refused(&task_of(vec![field("rf", "id")]), &[l], &[park()]);
        assert!(w.contains("a plain number"), "{w}");
    }
}

// ---- ticket E4 (N14-L462): a list and a nested call result as call arguments ----

mod args {
    use super::*;
    use quartzite_mid::body::{FieldBind, FnBind, ParamBind, ParamShape, fn_symbol};

    fn pb(unit: &str, frac: u8) -> ParamBind {
        ParamBind {
            unit: Some(sym(unit)),
            frac,
            dec: 0,
            lo: -32768,
            hi: 32767,
            angle: false,
        }
    }

    /// A stub of two scalars (a list or an aggregate) and a result block: it stores both, in order.
    fn stub_bind(name: &str, shape: ParamShape, frac: u8) -> FnBind {
        let alpha = FieldBind {
            name: sym("alpha"),
            offset: 0,
            bytes: 4,
            unit: Some(sym("V")),
            frac,
            dec: 0,
            lo: -32768,
            hi: 32767,
        };
        let beta = FieldBind {
            name: sym("beta"),
            offset: 4,
            ..alpha.clone()
        };
        FnBind {
            name: sym(name),
            sym: fn_symbol(&sym(name)),
            params: Err("not flat".to_owned()),
            shapes: Ok(vec![shape]),
            results: 2,
            fields: vec![alpha, beta],
        }
    }

    /// `mix([x0, x1])` returns `(alpha, beta) = (x0, x1)`; `norm` takes them back as an aggregate.
    fn binds(frac: u8) -> [FnBind; 2] {
        let list = ParamShape::List(vec![pb("V", frac), pb("V", frac)]);
        let agg = ParamShape::Aggregate(vec![
            (sym("alpha"), pb("V", frac)),
            (sym("beta"), pb("V", frac)),
        ]);
        [stub_bind("mix", list, frac), stub_bind("norm", agg, frac)]
    }

    fn stubs() -> Extra {
        let one = |n: &str| {
            format!(
                "fn @fn.{n}.run(v0: i32, v1: i32, v2: i32) -> void {{\nb0():\n    store data plain v2, v0\n    \
                 v3: i32 = iconst 4\n    v4: i32 = add.wrap v2, v3\n    store data plain v4, v1\n    ret\n}}\n"
            )
        };
        let spans: String = ["mix", "norm"]
            .iter()
            .flat_map(|n| (0..5).map(move |i| format!("span @fn.{n}.run b0.{i} generated(stub)\n")))
            .collect();
        Extra {
            data: Vec::new(),
            stubs: Some(format!(
                "lir 1\nunit stubs context ctx.pidt\nspace data bits 32\n{}{}{spans}",
                one("mix"),
                one("norm")
            )),
            start: None,
        }
    }

    /// Two pid results `r0 r1`, then `let o = norm(<inner>)`.
    fn task_calling(steps: &[(i64, i64)], inner: Rich) -> Task {
        let mut t = task(steps, false, true);
        t.body.push(Stmt::Bind {
            name: sym("o"),
            ty: RichTy::Value,
            value: Rich::Call {
                callee: sym("norm"),
                args: vec![inner],
            },
            span: span(),
        });
        t
    }

    fn mix_of(items: Vec<Rich>) -> Rich {
        Rich::Call {
            callee: sym("mix"),
            args: vec![Rich::List(items)],
        }
    }

    fn bound(n: &str) -> Rich {
        Rich::Bound(sym(n))
    }

    fn lower_args(t: &Task, fns: &[FnBind]) -> Result<LirUnit, MidFailure> {
        let (unit, space, own) = (sym("ctx.pidt"), sym("data"), [Cfg::esc().item()]);
        let p = esc_period();
        task_unit(&BodyInput {
            unit: &unit,
            task: t,
            outputs: &[],
            pwms: &[],
            sensors: &[],
            fns,
            counts: &[],
            latest_binds: &[],
            consts: &own,
            space: (&space, 32),
            period_s: Some(&p),
        })
    }

    /// The two words the last call stored, after the run.
    fn run(steps: &[(i64, i64)], frac: u8) -> Vec<i128> {
        let t = task_calling(steps, mix_of(vec![bound("r0"), bound("r1")]));
        let u = lower_args(&t, &binds(frac)).unwrap_or_else(|e| panic!("{e:?}"));
        let mut blocks: Vec<(u32, String)> = u
            .data
            .iter()
            .filter_map(|d| {
                let n = d.sym.as_str().strip_prefix("ctx.pidt.call.")?;
                Some((n.parse().ok()?, d.sym.as_str().to_owned()))
            })
            .collect();
        blocks.sort();
        let (_, last) = blocks.last().cloned().expect("a call block");
        let dump = [(last.clone(), 0), (last, 4)];
        execute_with(u, &dump, (false, false), &stubs())
            .into_iter()
            .map(i128::from)
            .collect()
    }

    #[test]
    fn pid_results_pass_through_a_list_and_a_nested_aggregate_field_by_field() {
        for steps in [
            [(1000, 0), (-700, 0)],
            [(2047, -300), (-5, 3000)],
            [(0, 0), (1, 0)],
            [(30000, -30000), (-30000, 30000)],
        ] {
            let (res, _, _) = oracle(&steps, (false, false), &Aw::BackCalc);
            assert_eq!(run(&steps, 11), res, "steps {steps:?}");
        }
    }

    /// A list element at a coarser scale takes `round_even(m / 4)` of the pid result.
    #[test]
    fn a_list_element_at_another_scale_is_converted_exactly() {
        let steps = [(1001, 0), (-1003, 0)];
        let (res, _, _) = oracle(&steps, (false, false), &Aw::BackCalc);
        let got = run(&steps, 9);
        for (g, m) in got.iter().zip(&res) {
            assert_eq!(*g, r(*m, 4).round_even(), "from {m}");
        }
    }

    fn refused_args(inner: Rich, fns: &[FnBind]) -> String {
        refusal(lower_args(&task_calling(&[(1, 0), (2, 0)], inner), fns))
    }

    #[test]
    fn a_list_or_aggregate_that_does_not_fit_is_refused_by_name() {
        let w = refused_args(mix_of(vec![bound("r0")]), &binds(11));
        assert!(w.contains("`mix`") && w.contains("1 element"), "{w}");
        let w = refused_args(mix_of(vec![bound("r0"), bound("nobody")]), &binds(11));
        assert!(
            w.contains("element 1") && w.contains("not a literal"),
            "{w}"
        );
    }

    #[test]
    fn a_scalar_for_a_list_and_a_list_for_an_aggregate_are_refused_by_name() {
        // a scalar where the parameter is a list, and a list where it is an aggregate
        let scalar = Rich::Call {
            callee: sym("mix"),
            args: vec![bound("r0")],
        };
        let w = refused_args(scalar, &binds(11));
        assert!(w.contains("`mix`") && w.contains("pass a list"), "{w}");
        let w = refused_args(Rich::List(vec![bound("r0"), bound("r1")]), &binds(11));
        assert!(w.contains("`norm`") && w.contains("call result"), "{w}");
    }

    #[test]
    fn a_pid_result_is_no_aggregate_and_a_unit_mismatch_is_refused() {
        let w = refused_args(bound("r0"), &binds(11));
        assert!(
            w.contains("`r0`") && w.contains("no held reference or call result"),
            "{w}"
        );
        // a unit mismatch of an element
        let mut other = binds(11);
        other[0].shapes = Ok(vec![ParamShape::List(vec![pb("A", 11), pb("V", 11)])]);
        let w = refused_args(mix_of(vec![bound("r0"), bound("r1")]), &other);
        assert!(
            w.contains("`r0`") && w.contains("unit `V`") && w.contains("unit `A`"),
            "{w}"
        );
    }
}

/// One row of the reversal table: the mantissa words are written out, not read from the oracle.
struct Row {
    id: &'static str,
    aw: Aw,
    face: (bool, bool),
    i0: i32,
    es: &'static [i64],
    out: &'static [i128],
    i1: i128,
}

const B: (bool, bool) = (true, true);
const P: (bool, bool) = (true, false);
const N: (bool, bool) = (false, true);
const O: (bool, bool) = (false, false);

const ROWS: [Row; 19] = {
    use Aw::{BackCalc as Bc, Clamp as Cl};
    [
        Row {
            id: "E1",
            aw: Cl,
            face: B,
            i0: 3000,
            es: &[100],
            out: &[3080],
            i1: 3000,
        },
        Row {
            id: "E2",
            aw: Cl,
            face: B,
            i0: 3000,
            es: &[-100],
            out: &[2920],
            i1: 2994,
        },
        Row {
            id: "E3",
            aw: Cl,
            face: B,
            i0: -3000,
            es: &[100],
            out: &[-2920],
            i1: -2994,
        },
        Row {
            id: "E4",
            aw: Cl,
            face: B,
            i0: -3000,
            es: &[-100],
            out: &[-3080],
            i1: -3000,
        },
        Row {
            id: "E5a",
            aw: Cl,
            face: B,
            i0: 0,
            es: &[100],
            out: &[80],
            i1: 0,
        },
        Row {
            id: "E5b",
            aw: Cl,
            face: B,
            i0: 0,
            es: &[-100],
            out: &[-80],
            i1: 0,
        },
        Row {
            id: "E6",
            aw: Cl,
            face: B,
            i0: 2,
            es: &[-100, -100],
            out: &[-78, -84],
            i1: -4,
        },
        Row {
            id: "E7a",
            aw: Cl,
            face: B,
            i0: 3000,
            es: &[-25],
            out: &[2980],
            i1: 2998,
        },
        Row {
            id: "E8",
            aw: Bc,
            face: B,
            i0: 30000,
            es: &[-100],
            out: &[24576],
            i1: 29994,
        },
        Row {
            id: "E9",
            aw: Bc,
            face: B,
            i0: -30000,
            es: &[-100],
            out: &[-24576],
            i1: -30000,
        },
        Row {
            id: "E10",
            aw: Bc,
            face: B,
            i0: -30000,
            es: &[100],
            out: &[-24576],
            i1: -29994,
        },
        Row {
            id: "E11",
            aw: Bc,
            face: B,
            i0: 30000,
            es: &[100],
            out: &[24576],
            i1: 30000,
        },
        Row {
            id: "E12",
            aw: Cl,
            face: B,
            i0: 20,
            es: &[-100; 5],
            out: &[-60, -66, -72, -78, -84],
            i1: -4,
        },
        Row {
            id: "E13",
            aw: Cl,
            face: B,
            i0: 100,
            es: &[5, 5, 5],
            out: &[104, 104, 104],
            i1: 100,
        },
        Row {
            id: "S1",
            aw: Cl,
            face: P,
            i0: -3000,
            es: &[100],
            out: &[-2920],
            i1: -3000,
        },
        Row {
            id: "S2",
            aw: Cl,
            face: N,
            i0: 3000,
            es: &[-100],
            out: &[2920],
            i1: 3000,
        },
        Row {
            id: "S3",
            aw: Cl,
            face: P,
            i0: 3000,
            es: &[-100],
            out: &[2920],
            i1: 2994,
        },
        Row {
            id: "S4",
            aw: Cl,
            face: O,
            i0: 3000,
            es: &[-100],
            out: &[2920],
            i1: 2994,
        },
        Row {
            id: "S5",
            aw: Cl,
            face: O,
            i0: 3000,
            es: &[100],
            out: &[3080],
            i1: 3006,
        },
    ]
};

/// 4.12 step 7(c), N14-L601: with both bools set `di` is held only when `di * st.i >= 0`
/// (`st.i` as stored before the step). Vector E1-E13 (E7a: even `i`, tie agrees with N14-L600
/// being open) and S1-S5; every `out` and `i1` is exact arithmetic by hand.
#[test]
fn error_reversal_with_both_bools_set_follows_the_hold_of_step_7() {
    for row in ROWS {
        let cfg = Cfg {
            aw: row.aw,
            ..Cfg::esc()
        };
        let steps = errors(row.es);
        let got = run_from(row.i0, &steps, row.face, &cfg);
        let want: Vec<i128> = row
            .out
            .iter()
            .copied()
            .chain([row.i1, i128::from(*row.es.last().expect("a step"))])
            .collect();
        assert_eq!(got, want, "row {}", row.id);
    }
}

/// The sign logic over single steps from stored states on both sides of zero, both bools set; the
/// oracle encodes the rule independently of the lowering.
#[test]
fn the_both_bools_hold_sweeps_every_sign_pair_against_the_oracle() {
    for i0 in [-3000, -1, 0, 1, 3000] {
        for e in [-100, -1, 0, 1, 100] {
            for aw in [Aw::Clamp, Aw::BackCalc] {
                check_from(i0, &errors(&[e]), B, &Cfg { aw, ..Cfg::esc() });
            }
        }
    }
}

// ---- pid over a decimal scale: Q25517 pct_form_not_built ----

/// The one `Q25517` diagnostic a `MidFailure::User` carries, rendered.
fn q25517(r: Result<LirUnit, MidFailure>) -> String {
    match r {
        Err(MidFailure::User(ds)) => {
            assert_eq!(ds.len(), 1, "exactly one diagnostic");
            let text = format!("{:?}", ds[0]);
            assert_eq!(ds[0].code().to_string(), "Q25517", "{text}");
            text
        }
        other => panic!("expected Q25517, got {:?}", other.map(|_| ())),
    }
}

fn lower_cfg(cfg: &Cfg) -> Result<LirUnit, MidFailure> {
    lower(
        &task(&errors(&[1]), false, true),
        cfg,
        Some(&esc_period()),
        &[],
    )
}

#[test]
fn pid_pct_q_refused_q25517() {
    let t = q25517(lower_cfg(&Cfg {
        q_pct: true,
        ..Cfg::esc()
    }));
    assert!(t.contains("pct") && t.contains("binary"), "{t}");
}

#[test]
fn pid_pct_u_refused_q25517() {
    let t = q25517(lower_cfg(&Cfg {
        u_pct: true,
        ..Cfg::esc()
    }));
    assert!(t.contains("pct") && t.contains("binary"), "{t}");
}

#[test]
fn pid_pct_both_refused_q25517() {
    q25517(lower_cfg(&Cfg {
        q_pct: true,
        u_pct: true,
        ..Cfg::esc()
    }));
}

#[test]
fn pid_binary_unchanged() {
    assert!(lower_cfg(&Cfg::esc()).is_ok());
}
