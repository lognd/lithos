//! Ticket ~A48ERTN (F3): a `Duty3` written by `pwm.duty(..) commit` to a `Saturating<Pwm3>` group
//! (quartzite 5.1a rules 6 and 11, decisions N14-Q301, N14-L445 and N14-L461). The interpreter runs
//! the task over a stub of the fn that fills the result block; the compare values and the two bytes
//! of the face are compared with values computed here from the front's own compare conversion and a
//! clamp bound stated as a constant.
#![allow(clippy::cast_possible_truncation)]

use std::collections::BTreeMap;
use std::fmt::Write;

use quartzite_front::{Param, ParamTy, PwmTake, Rich, RichTy, Stmt, Task, items::duty_compare};
use quartzite_lir::{
    AccessClass, AddressMap, Extent, InterpRun, LirMemory, LirUnit, RamMode, ScriptWorld, Symbol,
    TraceEnd, TraceEvent, interpret_in, parse_unit, verify_all,
};
use quartzite_mid::body::{
    BodyInput, FieldBind, FnBind, PinWrite, PwmBind, body_symbol, entry_symbol, fn_symbol,
    task_unit,
};
use quartzite_mid::{MidDefect, MidFailure};
use regolith_diag::Span;
use regolith_num::Exact;

const CCR: [u64; 3] = [0x4001_2c34, 0x4001_2c38, 0x4001_2c3c];
const FACE: u64 = 0x7000_0000;

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn span() -> Span {
    Span {
        file: "esc.qz".to_owned(),
        line: 44,
        col: 1,
        end_line: 44,
        end_col: 60,
    }
}

fn ratio(n: i64, d: i64) -> Exact {
    Exact::ratio(n, d).expect("a ratio")
}

fn take(arr: u32) -> PwmTake {
    PwmTake {
        timer: sym("tim1"),
        center: true,
        repeat: 1,
        brk: true,
        psc: 0,
        arr,
        rcr: 1,
        hz: Exact::from_int(20_000),
    }
}

fn bind(arr: u32, bits: u8, max: Exact, channels: usize) -> PwmBind {
    PwmBind {
        param: 0,
        take: take(arr),
        writes: CCR[..channels]
            .iter()
            .map(|&addr| PinWrite {
                addr,
                value: 0,
                bits,
            })
            .collect(),
        space: sym("data"),
        max: Some(max),
    }
}

fn field(name: &str, offset: u32, frac: u8) -> FieldBind {
    FieldBind {
        name: sym(name),
        offset,
        bytes: 4,
        unit: None,
        frac,
        dec: 0,
        lo: -32768,
        hi: 32767,
    }
}

/// `fn flat() -> Duty3`: three result words at the scale `2^-13`.
fn flat() -> FnBind {
    FnBind {
        name: sym("flat"),
        sym: fn_symbol(&sym("flat")),
        params: Ok(Vec::new()),
        shapes: Ok(Vec::new()),
        results: 3,
        fields: vec![field("a", 0, 13), field("b", 4, 13), field("c", 8, 13)],
    }
}

/// The stub of `flat`: stores the three mantissas into its result block.
fn stub(m: [i32; 3]) -> String {
    let mut t = String::from(
        "lir 1\nunit stubs context ctx.pidt\nspace data bits 32\nfn @fn.flat.run(v0: i32) -> void {\nb0():\n",
    );
    for (k, x) in m.iter().enumerate() {
        write!(
            t,
            "    v{a}: i32 = iconst {off}\n    v{b}: i32 = add.wrap v0, v{a}\n    v{c}: i32 = iconst {x}\n    store data plain v{b}, v{c}\n",
            a = 3 * k + 1,
            b = 3 * k + 2,
            c = 3 * k + 3,
            off = 4 * k,
        ).expect("a string takes a write");
    }
    t.push_str("    ret\n}\n");
    let n = t.lines().filter(|l| l.starts_with("    ")).count();
    for i in 0..n {
        writeln!(t, "span @fn.flat.run b0.{i} generated(stub)").expect("a string takes a write");
    }
    t
}

/// `let d = flat(); pwm.duty(<d or the call>) commit at tim1.update;`
fn task(direct: bool, saturating: bool) -> Task {
    let call = Rich::Call {
        callee: sym("flat"),
        args: Vec::new(),
    };
    let mut body = Vec::new();
    if !direct {
        body.push(Stmt::Bind {
            name: sym("d"),
            ty: RichTy::Value,
            value: call.clone(),
            span: span(),
        });
    }
    body.push(Stmt::Duty {
        param: 0,
        value: if direct { call } else { Rich::Bound(sym("d")) },
        timer: sym("tim1"),
        event: sym("update"),
        at: span(),
        span: span(),
    });
    Task {
        name: sym("pidt"),
        params: vec![Param {
            name: sym("pwm"),
            ty: if saturating {
                ParamTy::Saturating(sym("Pwm3"))
            } else {
                ParamTy::Pwm
            },
            span: span(),
        }],
        aggregates: Vec::new(),
        states: Vec::new(),
        locals: Vec::new(),
        body,
        span: span(),
    }
}

fn lower(t: &Task, b: &PwmBind, f: &FnBind) -> Result<LirUnit, MidFailure> {
    let (unit, space) = (sym("ctx.pidt"), sym("data"));
    task_unit(&BodyInput {
        unit: &unit,
        task: t,
        outputs: &[],
        pwms: std::slice::from_ref(b),
        sensors: &[],
        fns: std::slice::from_ref(f),
        counts: &[],
        latest_binds: &[],
        consts: &[],
        space: (&space, 32),
        period_s: None,
    })
}

fn refusal(r: Result<LirUnit, MidFailure>) -> String {
    match r {
        Err(MidFailure::Defect(MidDefect::Unsupported(w))) => w,
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
}

/// What a run stored: the value of each compare register (in channel order) and the face bytes.
#[derive(Debug, PartialEq, Eq)]
struct Run {
    compares: Vec<u64>,
    face: Option<(u64, u64)>,
}

/// Runs the entry, then a driver that stores the two face bytes (when the unit has them).
fn run(unit: LirUnit, mantissas: [i32; 3]) -> Run {
    run_stub(unit, &stub(mantissas))
}

/// `run` with the text of the stub of the fn given.
fn run_stub(unit: LirUnit, stub_text: &str) -> Run {
    let has_face = unit
        .data
        .iter()
        .any(|d| d.sym.as_str() == "ctx.pidt.sat.pwm.pos");
    let mut text = String::from("lir 1\nunit drv context ctx.pidt\nspace data bits 32\n");
    text.push_str("fn @main() -> void {\nb0():\n    v0: i32 = iconst 1879048192\n");
    text.push_str("    call @ctx.pidt.entry()\n");
    if has_face {
        for (k, half) in ["pos", "neg"].iter().enumerate() {
            write!(
                text,
                "    v{a}: i32 = addr @ctx.pidt.sat.pwm.{half}\n    v{b}: i8 = load data plain v{a}\n    v{c}: i32 = zext v{b}\n    store data mmio1 v0, v{c}\n",
                a = 1 + 3 * k,
                b = 2 + 3 * k,
                c = 3 + 3 * k,
            ).expect("a string takes a write");
        }
    }
    text.push_str("    ret\n}\n");
    let count = text.lines().filter(|l| l.starts_with("    ")).count();
    for i in 0..count {
        writeln!(text, "span @main b0.{i} generated(drv)").expect("a string takes a write");
    }
    let driver = parse_unit(text.as_bytes()).unwrap_or_else(|e| panic!("driver: {e:?}\n{text}"));
    let stubs =
        parse_unit(stub_text.as_bytes()).unwrap_or_else(|e| panic!("stub: {e:?}\n{stub_text}"));
    let mut symbols = BTreeMap::new();
    symbols.insert(sym("main"), 0x0800_0101);
    symbols.insert(entry_symbol(&sym("ctx.pidt")), 0x0800_0201);
    symbols.insert(body_symbol(&sym("ctx.pidt")), 0x0800_0301);
    symbols.insert(sym("fn.flat.run"), 0x0800_0501);
    for (k, item) in unit.data.iter().enumerate() {
        symbols.insert(item.sym.clone(), 0x2000_0000 + 16 * k as u64);
    }
    let units = [unit, driver, stubs];
    let build = verify_all(&units, &[]).unwrap_or_else(|why| panic!("refused: {why:?}"));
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
    let plan = InterpRun {
        build: &build,
        entry: &entry,
        args: &[],
        map: &map,
        ram: RamMode::Initialised,
        step_limit: 100_000,
    };
    let mut world = ScriptWorld::new(Vec::new(), Vec::new());
    let tr = interpret_in(&plan, &mut mem, &mut world).expect("runs");
    assert!(matches!(tr.end, TraceEnd::Ret(None)), "{:?}", tr.end);
    let stores: Vec<(u64, u64)> = tr
        .events
        .iter()
        .filter_map(|event| match event {
            TraceEvent::Access {
                class: AccessClass::Mmio1,
                store: true,
                addr,
                value,
                ..
            } => Some((*addr, *value)),
            _ => None,
        })
        .collect();
    let compares = stores
        .iter()
        .filter(|(a, _)| CCR.contains(a))
        .map(|(_, v)| *v)
        .collect();
    let face: Vec<u64> = stores
        .iter()
        .filter(|(a, _)| *a == FACE)
        .map(|(_, v)| *v)
        .collect();
    Run {
        compares,
        face: match face.as_slice() {
            [p, n] => Some((*p, *n)),
            [] => None,
            other => panic!("{other:?}"),
        },
    }
}

/// The compare of the duty `m / 2^13` clamped into `0..=hi`, by the front's own conversion.
fn oracle(m: i32, hi: i32, arr: u32) -> u64 {
    let clamped = i64::from(m.clamp(0, hi));
    u64::from(duty_compare(&ratio(clamped, 8192), &take(arr)).expect("a compare"))
}

fn check(direct: bool, b: &PwmBind, hi: i32, vectors: &[[i32; 3]]) {
    let t = task(direct, true);
    for m in vectors {
        let u = lower(&t, b, &flat()).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run(u, *m);
        let want: Vec<u64> = m.iter().map(|x| oracle(*x, hi, b.take.arr)).collect();
        let clamped = u64::from(m.iter().any(|x| *x < 0 || *x > hi));
        assert_eq!(got.compares, want, "compares at {m:?}");
        assert_eq!(got.face, Some((clamped, clamped)), "face at {m:?}");
    }
}

/// Mantissas at `2^-13` around the bound `7208` of `88%` (`0.88 * 8192 = 7208.96`), zero, and the
/// two ties of `m * 4250 / 8192`.
const VECTORS: [[i32; 3]; 9] = [
    [0, 0, 0],
    [7208, 7207, 1],
    [7209, 100, 100],
    [8192, 4096, 4096],
    [-1, 100, 100],
    [100, -32768, 100],
    [100, 100, 32767],
    [2048, 6144, 2047],
    [1, 2, 4095],
];

#[test]
fn a_duty3_result_is_stored_clamped_and_converted_with_the_face_set() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    check(false, &b, 7208, &VECTORS);
}

#[test]
fn a_duty3_call_written_directly_equals_the_one_written_by_name() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    check(true, &b, 7208, &VECTORS);
}

#[test]
fn a_full_scale_bound_stores_the_reload_plus_one_for_a_hundred_percent() {
    let b = bind(4250, 32, Exact::one(), 3);
    let m = [8192, 8191, 9000];
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        m,
    );
    assert_eq!(got.compares, [4251, oracle(8191, 8192, 4250), 4251]);
    assert_eq!(got.face, Some((1, 1)), "9000 is above the bound");
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [8192, 0, 5],
    );
    assert_eq!(got.face, Some((0, 0)), "a full duty is not a clamp");
}

#[test]
fn a_sixteen_bit_compare_register_gets_a_narrowed_store() {
    let b = bind(4250, 16, ratio(22, 25), 3);
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [3000, 7000, 7300],
    );
    assert_eq!(
        got.compares,
        [
            oracle(3000, 7208, 4250),
            oracle(7000, 7208, 4250),
            oracle(7300, 7208, 4250)
        ]
    );
}

#[test]
fn a_pwm_parameter_without_a_face_stores_no_face() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let u = lower(&task(false, false), &b, &flat_ranged([(0, 7208); 3]))
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(u.data.iter().all(|d| !d.sym.as_str().contains(".sat.")));
    assert_eq!(run(u, [1, 2, 3]).face, None);
}

#[test]
fn a_duty3_that_is_not_a_ratio_of_three_fields_is_refused_by_name() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let t = task(false, true);
    let mut f = flat();
    f.fields.pop();
    let w = refusal(lower(&t, &b, &f));
    assert!(w.contains("`c`") && w.contains("Duty3"), "{w}");
    let mut f = flat();
    f.fields[1].frac = 12;
    let w = refusal(lower(&t, &b, &f));
    assert!(w.contains("one scale") && w.contains("Duty3"), "{w}");
    let mut f = flat();
    f.fields[0].unit = Some(sym("V"));
    let w = refusal(lower(&t, &b, &f));
    assert!(w.contains("plain ratio") && w.contains("`V`"), "{w}");
    let mut f = flat();
    f.fields[2].bytes = 2;
    let w = refusal(lower(&t, &b, &f));
    assert!(w.contains("one word"), "{w}");
}

#[test]
fn a_value_that_is_no_call_result_is_refused() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let mut t = task(false, true);
    t.body[1] = Stmt::Duty {
        param: 0,
        value: Rich::Bound(sym("nobody")),
        timer: sym("tim1"),
        event: sym("update"),
        at: span(),
        span: span(),
    };
    let w = refusal(lower(&t, &b, &flat()));
    assert!(w.contains("`nobody`") && w.contains("call result"), "{w}");
}

#[test]
fn a_group_of_other_than_three_channels_is_refused() {
    let two = bind(4250, 32, ratio(22, 25), 2);
    let w = refusal(lower(&task(false, true), &two, &flat()));
    assert!(w.contains("`Duty3`") && w.contains("2 channels"), "{w}");
}

/// `fn one() -> fixed<i16, frac: 13>`: one result word, the unnamed field of a scalar result.
fn one() -> FnBind {
    FnBind {
        name: sym("one"),
        sym: fn_symbol(&sym("one")),
        params: Ok(Vec::new()),
        shapes: Ok(Vec::new()),
        results: 1,
        fields: vec![field("", 0, 13)],
    }
}

/// The stub of `one`: stores the mantissa `m` into its result word.
fn stub_one(m: i32) -> String {
    let mut t = format!(
        "lir 1\nunit stubs context ctx.pidt\nspace data bits 32\nfn @fn.one.run(v0: i32) -> void {{\nb0():\n    v1: i32 = iconst {m}\n    store data plain v0, v1\n    ret\n}}\n"
    );
    let n = t.lines().filter(|l| l.starts_with("    ")).count();
    for i in 0..n {
        writeln!(t, "span @fn.one.run b0.{i} generated(stub)").expect("a string takes a write");
    }
    t
}

/// `let d = one(); m.duty(d) commit at tim1.update;` on a single channel.
fn single_task(saturating: bool) -> Task {
    let mut t = task(false, saturating);
    t.body[0] = Stmt::Bind {
        name: sym("d"),
        ty: RichTy::Value,
        value: Rich::Call {
            callee: sym("one"),
            args: Vec::new(),
        },
        span: span(),
    };
    t
}

/// A scalar `fixed<i16, frac: 13>` duty on one channel (N14-L480 option A, speculative): the same clamp
/// `0..=hi`, compare conversion and face as one channel of a `Duty3`.
#[test]
fn a_scalar_duty_on_a_single_channel_is_stored_clamped_and_converted() {
    let b = bind(4250, 32, ratio(22, 25), 1);
    for m in [0, 1, 2047, 4096, 7208, 7209, 8192, 32767, -1, -32768] {
        let u = lower(&single_task(true), &b, &one()).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run_stub(u, &stub_one(m));
        let clamped = u64::from(!(0..=7208).contains(&m));
        assert_eq!(got.compares, [oracle(m, 7208, 4250)], "compare at {m}");
        assert_eq!(got.face, Some((clamped, clamped)), "face at {m}");
    }
}

/// A plain `Pwm` states no `max:`: the bound is `100%`, so a full duty is the reload plus one.
#[test]
fn a_scalar_duty_on_a_single_channel_without_max_clamps_at_a_hundred_percent() {
    let mut b = bind(4250, 32, Exact::one(), 1);
    b.max = None;
    for (m, want) in [
        (8192, 4251),
        (9000, 4251),
        (-5, 0),
        (4096, oracle(4096, 8192, 4250)),
    ] {
        let u = lower(&single_task(false), &b, &one()).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run_stub(u, &stub_one(m));
        assert_eq!(got.compares, [want], "compare at {m}");
        assert_eq!(got.face, None);
    }
}

/// The refusals of a scalar duty speak of a scalar duty on a single channel, not of a `Duty3`.
#[test]
fn a_single_channel_duty_that_is_no_scalar_is_refused_in_words_of_a_scalar() {
    let b = bind(4250, 32, ratio(22, 25), 1);
    // a three-field result is a Duty3, not a scalar
    let w = refusal(lower(&task(false, true), &b, &flat()));
    assert!(
        w.contains("scalar duty") && w.contains("single channel"),
        "{w}"
    );
    assert!(!w.contains("group of 1 channel"), "{w}");
    // a quantity is not a ratio
    let mut f = one();
    f.fields[0].unit = Some(sym("V"));
    let w = refusal(lower(&single_task(true), &b, &f));
    assert!(w.contains("scalar duty") && w.contains("`V`"), "{w}");
    // a unit named `pct` over a binary scale is no decimal percent: refused in the same words
    let mut f = one();
    f.fields[0].unit = Some(sym("pct"));
    let w = refusal(lower(&single_task(true), &b, &f));
    assert!(w.contains("scalar duty") && w.contains("`pct`"), "{w}");
    // not stored in one word
    let mut f = one();
    f.fields[0].bytes = 2;
    let w = refusal(lower(&single_task(true), &b, &f));
    assert!(w.contains("scalar duty") && w.contains("one word"), "{w}");
}

#[test]
fn a_compare_that_leaves_a_word_or_the_register_is_refused_by_name() {
    let t = task(false, true);
    let wide = bind(1 << 20, 32, ratio(22, 25), 3);
    let w = refusal(lower(&t, &wide, &flat()));
    assert!(w.contains("32-bit") && w.contains("compare"), "{w}");
    let narrow = bind(80_000, 16, ratio(22, 25), 3);
    let w = refusal(lower(&t, &narrow, &flat()));
    assert!(w.contains("16-bit") && w.contains("compare"), "{w}");
}

#[test]
fn the_face_is_two_one_byte_items_per_saturating_parameter() {
    // the face is two one-byte bss items per `Saturating` parameter, zero before the first write
    let b = bind(4250, 32, ratio(22, 25), 3);
    let u = lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}"));
    for n in ["pos", "neg"] {
        let item = u
            .data
            .iter()
            .find(|d| d.sym.as_str() == format!("ctx.pidt.sat.pwm.{n}"))
            .expect("a face byte");
        assert_eq!(item.align, 1);
    }
}

/// `fn one() -> pct<u16>`: one result word, 1/100 percent per count (N14-L491).
fn pct_one() -> FnBind {
    let mut f = one();
    f.fields[0].frac = 0;
    f.fields[0].dec = 4;
    f.fields[0].lo = 0;
    f.fields[0].hi = 65535;
    f
}

/// `pct_one` with the interval `0..=hi` (a ranged `pct<u16, 0%..=hi>`).
fn pct_ranged(hi: i128) -> FnBind {
    let mut f = pct_one();
    f.fields[0].hi = hi;
    f
}

/// A refusal that is a user diagnostic: its code and note.
fn user_refusal(r: Result<LirUnit, MidFailure>) -> (String, String) {
    match r {
        Err(MidFailure::User(ds)) => {
            assert_eq!(ds.len(), 1, "one finding");
            (ds[0].code().to_string(), format!("{:?}", ds[0]))
        }
        other => panic!("expected a user diagnostic, got {:?}", other.map(|_| ())),
    }
}

/// Q11: a plain `Pwm` takes a decimal duty whose interval is inside 0% to 100% (its `max`).
#[test]
fn a_plain_pwm_takes_a_decimal_duty_interval_inside_its_range() {
    let b = bind(4250, 32, Exact::one(), 1);
    assert!(lower(&single_task(false), &b, &pct_ranged(10_000)).is_ok());
    let under = bind(4250, 32, ratio(22, 25), 1);
    assert!(lower(&single_task(false), &under, &pct_ranged(8_800)).is_ok());
}

/// Q11: a `Saturating` handle takes any interval, clamped.
#[test]
fn a_saturating_handle_takes_any_decimal_duty_interval() {
    let b = bind(4250, 32, Exact::one(), 1);
    assert!(lower(&single_task(true), &b, &pct_one()).is_ok());
}

/// Q11: the plain `pct<u16>` (0%..=655.35%) is Q25513 and the note names the interval.
#[test]
fn a_plain_pwm_refuses_the_full_pct_width_interval() {
    let b = bind(4250, 32, Exact::one(), 1);
    let (code, note) = user_refusal(lower(&single_task(false), &b, &pct_one()));
    assert_eq!(code, "Q25513");
    assert!(note.contains("655.35%"), "{note}");
}

/// Q11: one count past 100% is Q25513.
#[test]
fn a_plain_pwm_refuses_one_count_past_full() {
    let b = bind(4250, 32, Exact::one(), 1);
    let (code, note) = user_refusal(lower(&single_task(false), &b, &pct_ranged(10_001)));
    assert_eq!(code, "Q25513");
    assert!(note.contains("100.01%"), "{note}");
}

/// Q11: a `max` under 100% makes 0%..=100% too wide.
#[test]
fn a_plain_pwm_refuses_an_interval_past_its_max() {
    let under = bind(4250, 32, ratio(22, 25), 1);
    let (code, note) = user_refusal(lower(&single_task(false), &under, &pct_ranged(10_000)));
    assert_eq!(code, "Q25513");
    assert!(note.contains("88"), "{note}");
}

/// The compare of the duty `m / 10^4` clamped into `0..=hi`, by the front's own conversion.
fn pct_oracle(m: i32, hi: i32, arr: u32) -> u64 {
    let clamped = i64::from(m.clamp(0, hi));
    u64::from(duty_compare(&ratio(clamped, 10_000), &take(arr)).expect("a compare"))
}

/// A run-time `pct<u16>` on a single channel (N14-L491, queued part of N14-L492): clamped to
/// `0..=floor(max 10^4)`, converted `(m counts + 5000) / 10000`, and the face of a `Saturating`.
#[test]
fn a_run_time_pct_u16_duty_is_stored_clamped_and_converted_exactly() {
    let b = bind(4250, 32, ratio(22, 25), 1);
    for m in [
        0, 1, 3750, 5000, 8799, 8800, 8801, 10_000, 12_345, 65_535, 2, 4, 6, 9, 11,
    ] {
        let u = lower(&single_task(true), &b, &pct_one()).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run_stub(u, &stub_one(m));
        let clamped = u64::from(m > 8800);
        assert_eq!(got.compares, [pct_oracle(m, 8800, 4250)], "compare at {m}");
        assert_eq!(got.face, Some((clamped, clamped)), "face at {m}");
    }
}

#[test]
fn every_pct_count_converts_as_the_front_converts_a_ratio() {
    // all 10001 counts of 0..=100%, with a bound of 100% (the reload plus one at the top)
    let mut b = bind(4250, 32, Exact::one(), 1);
    b.max = None;
    for m in (0..=10_000).step_by(7).chain([9_999, 10_000]) {
        let u =
            lower(&single_task(false), &b, &pct_ranged(10_000)).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run_stub(u, &stub_one(m));
        let want = if m >= 10_000 {
            4251
        } else {
            pct_oracle(m, 10_000, 4250)
        };
        assert_eq!(got.compares, [want], "compare at {m}");
    }
}

#[test]
fn a_decimal_scale_beside_a_binary_one_on_a_duty_is_refused() {
    let b = bind(4250, 32, ratio(22, 25), 1);
    let mut f = pct_one();
    f.fields[0].frac = 3;
    let w = refusal(lower(&single_task(true), &b, &f));
    assert!(w.contains("scalar duty") && w.contains("decimal"), "{w}");
}

#[test]
fn a_quantity_over_a_decimal_scale_is_no_scalar_duty() {
    let b = bind(4250, 32, ratio(22, 25), 1);
    let mut f = pct_one();
    f.fields[0].unit = Some(sym("V"));
    let w = refusal(lower(&single_task(true), &b, &f));
    assert!(w.contains("scalar duty") && w.contains("`V`"), "{w}");
}

/// N14-L583: a `Duty3` with a `pct` field is `Q25517 pct_form_not_built`, both conversions printed.
fn pct_duty3(dec: u8, hi: i128) -> FnBind {
    let mut f = flat();
    f.fields[1].frac = 0;
    f.fields[1].dec = dec;
    f.fields[1].lo = 0;
    f.fields[1].hi = hi;
    f
}

fn assert_q25517(r: Result<LirUnit, MidFailure>) {
    let (code, note) = user_refusal(r);
    assert_eq!(code, "Q25517", "{note}");
    assert!(note.contains("write the triple as binary fixed"), "{note}");
    assert!(
        note.contains("convert each field with `.to(fixed<i16, frac: 13>, .round, .sat)`"),
        "{note}"
    );
}

#[test]
fn duty3_pct_field_refused_q25517() {
    let b3 = bind(4250, 32, ratio(22, 25), 3);
    assert_q25517(lower(&task(false, true), &b3, &pct_duty3(4, 65535)));
}

#[test]
fn duty3_pct8_field_refused_q25517() {
    let b3 = bind(4250, 32, ratio(22, 25), 3);
    assert_q25517(lower(&task(false, true), &b3, &pct_duty3(2, 255)));
}

#[test]
fn duty3_binary_unchanged() {
    let b3 = bind(4250, 32, ratio(22, 25), 3);
    lower(&task(false, true), &b3, &flat()).unwrap_or_else(|e| panic!("{e:?}"));
}

#[test]
fn a_decimal_compare_that_leaves_the_register_is_refused() {
    let narrow = bind(80_000, 16, ratio(22, 25), 1);
    let w = refusal(lower(&single_task(true), &narrow, &pct_one()));
    assert!(w.contains("16-bit") && w.contains("compare"), "{w}");
}

/// `pct_one` at the scale of `pct<u8>` (one count is 1%, `100% = 100`; N14-L491), interval `0..=hi`.
fn pct8(hi: i128) -> FnBind {
    let mut f = pct_one();
    f.fields[0].dec = 2;
    f.fields[0].hi = hi;
    f
}

/// The compare of the duty `m / 100` clamped into `0..=hi`, by the front's own conversion.
fn pct8_oracle(m: i32, hi: i32, arr: u32) -> u64 {
    let clamped = i64::from(m.clamp(0, hi));
    u64::from(duty_compare(&ratio(clamped, 100), &take(arr)).expect("a compare"))
}

/// A run-time `pct<u8>` duty: every count of its interval converts as the front converts the
/// ratio `m / 100`, a plain `Pwm` takes `0..=100` only, `0..=255` is `Q25513` naming `255%`.
#[test]
fn a_run_time_pct_u8_duty_is_exact_or_refused_by_name() {
    let mut b = bind(4250, 32, Exact::one(), 1);
    b.max = None;
    for m in 0..=100 {
        let u = lower(&single_task(false), &b, &pct8(100)).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run_stub(u, &stub_one(m));
        let want = if m == 100 {
            4251
        } else {
            pct8_oracle(m, 100, 4250)
        };
        assert_eq!(got.compares, [want], "compare at {m}");
    }
}

/// A plain `Pwm` refuses a `pct<u8>` interval past 100%, naming it.
#[test]
fn a_plain_pwm_refuses_a_pct_u8_interval_past_full() {
    let mut b = bind(4250, 32, Exact::one(), 1);
    b.max = None;
    let (code, note) = user_refusal(lower(&single_task(false), &b, &pct8(255)));
    assert_eq!(code, "Q25513");
    assert!(note.contains("255%"), "{note}");
    let (code, note) = user_refusal(lower(&single_task(false), &b, &pct8(101)));
    assert_eq!(code, "Q25513");
    assert!(note.contains("101%"), "{note}");
}

/// A `Saturating` handle clamps a `pct<u8>` duty at its `max` and reports it.
#[test]
fn a_saturating_pwm_clamps_a_pct_u8_duty_and_sets_the_face() {
    let s = bind(4250, 32, ratio(22, 25), 1);
    for m in [0, 1, 50, 87, 88, 89, 100, 255] {
        let u = lower(&single_task(true), &s, &pct8(255)).unwrap_or_else(|e| panic!("{e:?}"));
        let got = run_stub(u, &stub_one(m));
        let clamped = u64::from(m > 88);
        assert_eq!(got.compares, [pct8_oracle(m, 88, 4250)], "compare at {m}");
        assert_eq!(got.face, Some((clamped, clamped)), "face at {m}");
    }
}

/// D1b (N14-L756): the stored compare is `min(nearest(m counts / den), floor(B counts))`. At
/// `max: 33.37%` over 1000 counts the bound mantissa is `2733` (`0.3337 * 8192 = 2733.5`), nearest
/// gives `334` and the cap gives `floor(333.7) = 333`.
#[test]
fn compare_count_is_min_of_nearest_and_floor_bound() {
    let b = bind(1000, 32, ratio(3337, 10_000), 3);
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [2733, 8192, 0],
    );
    assert_eq!(got.compares, [333, 333, 0]);
}

/// D1b: a bound whose product with the counts is an integer is not lowered by the cap.
#[test]
fn an_aligned_bound_keeps_its_nearest_compare() {
    let b = bind(1000, 32, ratio(1, 2), 3);
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [4096, 2048, 1],
    );
    assert_eq!(got.compares, [500, 250, 0]);
}

/// D1b (N14-L756): `max: 0%` is legal and forces every compare to 0.
#[test]
fn a_zero_max_forces_every_compare_to_zero() {
    let b = bind(1000, 32, ratio(0, 1), 3);
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [0, 5, 8192],
    );
    assert_eq!(got.compares, [0, 0, 0]);
}

/// D1b: a zero bound clamps a nonzero duty, so the face is set.
#[test]
fn a_zero_max_sets_the_face_for_a_nonzero_duty() {
    let b = bind(1000, 32, ratio(0, 1), 3);
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [0, 5, 0],
    );
    assert_eq!(got.face, Some((1, 1)));
}

/// D1b (N14-L756): `max: 150%` bounds at `100%`, so a full duty stores the reload plus one.
#[test]
fn a_max_over_a_hundred_percent_bounds_at_a_hundred_percent() {
    let b = bind(1000, 32, ratio(3, 2), 3);
    let got = run(
        lower(&task(false, true), &b, &flat()).unwrap_or_else(|e| panic!("{e:?}")),
        [8192, 4096, 9000],
    );
    assert_eq!(got.compares, [1001, 500, 1001]);
}

/// `fn flat() -> Duty3` whose fields hold the intervals given, in channel order.
fn flat_ranged(lo_hi: [(i128, i128); 3]) -> FnBind {
    let mut f = flat();
    for (fb, (lo, hi)) in f.fields.iter_mut().zip(lo_hi) {
        fb.lo = lo;
        fb.hi = hi;
    }
    f
}

/// A refusal that is one user diagnostic: its code and the text of its note.
fn one_finding(r: Result<LirUnit, MidFailure>) -> (String, String) {
    user_refusal(r)
}

/// D1b: a plain `Pwm3` takes a `Duty3` whose three intervals are proved inside `0%..=max`.
#[test]
fn a_plain_pwm3_takes_a_proven_duty3() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let f = flat_ranged([(0, 7208), (0, 100), (100, 7208)]);
    assert!(lower(&task(false, false), &b, &f).is_ok());
}

/// D1b (rule 11, `Q25513 duty_out_of_range`): one diagnostic lists every violating field.
#[test]
fn a_plain_pwm3_refuses_every_unproven_field_in_one_diagnostic() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let f = flat_ranged([(0, 7208), (-1, 100), (0, 8192)]);
    let (code, note) = one_finding(lower(&task(false, false), &b, &f));
    assert_eq!(code, "Q25513");
    assert!(
        note.contains("Duty3.b") && note.contains("Duty3.c"),
        "{note}"
    );
    assert!(!note.contains("Duty3.a"), "{note}");
}

/// D1b: the fields are listed in channel order, not in the order of the result block.
#[test]
fn the_violating_fields_are_listed_in_channel_order() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let f = flat_ranged([(0, 8192), (0, 8192), (0, 8192)]);
    let (_, note) = one_finding(lower(&task(false, false), &b, &f));
    let (a, bb, c) = (
        note.find("Duty3.a"),
        note.find("Duty3.b"),
        note.find("Duty3.c"),
    );
    assert!(a < bb && bb < c && a.is_some(), "{note}");
}

/// D1b: the note names the bound `min(max,100%)` and the fix.
#[test]
fn the_duty3_note_names_the_bound_and_the_fix() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let f = flat_ranged([(0, 8192), (0, 100), (0, 100)]);
    let (_, note) = one_finding(lower(&task(false, false), &b, &f));
    assert!(note.contains("min(max,100%)"), "{note}");
    assert!(note.contains(".to(Duty, .round, .sat)"), "{note}");
    assert!(note.contains("88%"), "{note}");
}

/// D1b: a `max` over `100%` prints its bound as `100%`.
#[test]
fn a_max_over_a_hundred_percent_prints_the_bound_as_a_hundred_percent() {
    let b = bind(4250, 32, ratio(3, 2), 1);
    let (code, note) = user_refusal(lower(&single_task(false), &b, &pct_ranged(10_001)));
    assert_eq!(code, "Q25513");
    assert!(note.contains("bound 100%"), "{note}");
}

/// D1b: a zero `max` refuses a nonzero interval and prints the bound `0%`.
#[test]
fn a_zero_max_refuses_a_nonzero_interval_with_bound_zero() {
    let b = bind(4250, 32, ratio(0, 1), 1);
    let (code, note) = user_refusal(lower(&single_task(false), &b, &pct_ranged(1)));
    assert_eq!(code, "Q25513");
    assert!(note.contains("bound 0%"), "{note}");
}

/// D1b: a `Saturating` Duty3 group states the clamp on its face and refuses nothing.
#[test]
fn a_saturating_pwm3_takes_unproven_duty3_fields() {
    let b = bind(4250, 32, ratio(22, 25), 3);
    let f = flat_ranged([(-32768, 32767), (0, 8192), (0, 8192)]);
    assert!(lower(&task(false, true), &b, &f).is_ok());
}
