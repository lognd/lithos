//! `fixed<int<lo..=hi>, frac: f>` is read wherever a type is written (quartzite 8.1; pct follow-up C0,
//! decisions N14-L580..L585): the mantissa interval is exactly `lo..=hi`, the scale is `2^-f`,
//! `f` is `0..=31`, the bounds are whole numbers inside `i32` with `lo <= hi`, and every other
//! spelling is refused. The oracle is written here in exact integer arithmetic: a value bound is
//! `mantissa / 2^f`, compared with a decimal text by cross multiplication, never by a float.

use std::path::{Path, PathBuf};

use quartzite_front::items::fnbody::{FnRun, Opts, analyze};
use quartzite_front::{
    Board, Expr, FactDb, File, FrontFailure, Items, Num, RangeMode, Stmt, Ty, bind_board,
    check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

// ---------------------------------------------------------------- the task engine

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";
const BLINK_TASK: &str =
    "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn world() -> (FactDb, Board) {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("utf-8");
    let paths: Vec<String> = toml
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(str::to_owned)
        .collect();
    let bytes: Vec<(&str, Vec<u8>)> = paths.iter().map(|p| (p.as_str(), read(p))).collect();
    let files: Vec<File<'_>> = bytes
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&files).unwrap_or_else(|e| panic!("facts: {e:?}"));
    let carry = parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("board");
    (facts, board)
}

/// Blinky with its task replaced by `task`, a task named `blink` taking `led: Pin[Output]`.
fn with_task(task: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    assert!(src.contains(BLINK_TASK));
    let src = src.replace(BLINK_TASK, task);
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

fn ok(task: &str) -> Items {
    with_task(task).unwrap_or_else(|e| panic!("{task}: {e:?}"))
}

fn codes(got: Result<Items, FrontFailure>) -> Vec<String> {
    match got {
        Err(FrontFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        other => panic!("want findings, got {other:?}"),
    }
}

fn num(lo: i64, hi: i64, frac: u8) -> Ty {
    Ty::Num(Num {
        lo,
        hi,
        frac,
        dec: 0,
    })
}

// ---------------------------------------------------------------- the fn engine

fn run(src: &str, name: &str) -> FnRun {
    analyze(src, &Opts::default())
        .into_iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no fn {name}"))
}

fn codes_of(r: &FnRun) -> Vec<&'static str> {
    r.diags.iter().map(|d| d.code).collect()
}

/// `fn f(x: <ty>) -> <ty> { return x; }` and the one result field: (lo, hi, scale num, den).
fn identity(ty: &str) -> Option<(i128, i128, i128, i128)> {
    let src = format!("fn f(x: {ty}) -> {ty} {{ return x; }}");
    let r = run(&src, "f");
    let f = r.summary?.fields.into_iter().next()?;
    Some((f.lo, f.hi, f.scale.num, f.scale.den))
}

// ---------------------------------------------------------------- the oracle

/// `a/b == text` for a decimal `text` (`-0.0001220703125`), by cross multiplication in i128.
fn equals_decimal(a: i128, b: i128, text: &str) -> bool {
    let (neg, t) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    let (whole, frac) = t.split_once('.').unwrap_or((t, ""));
    let den = 10i128.pow(u32::try_from(frac.len()).expect("a short text"));
    let mut n: i128 = format!("{whole}{frac}").parse().expect("digits");
    if neg {
        n = -n;
    }
    // a/b == n/den  <=>  a * den == n * b (b > 0)
    a * den == n * b
}

/// One accepted row: the written type, its mantissa interval, `f`, and the exact value bounds as
/// decimal text (`None` where the bound is not a short decimal and only the ratio is checked).
struct Row {
    written: &'static str,
    lo: i64,
    hi: i64,
    f: u8,
    value_lo: Option<&'static str>,
    value_hi: Option<&'static str>,
}

const ACCEPT: [Row; 8] = [
    Row {
        written: "fixed<int<0..=8192>, frac: 13>",
        lo: 0,
        hi: 8192,
        f: 13,
        value_lo: Some("0"),
        value_hi: Some("1"),
    },
    Row {
        written: "fixed<int<-1..=8192>, frac: 13>",
        lo: -1,
        hi: 8192,
        f: 13,
        value_lo: Some("-0.0001220703125"),
        value_hi: Some("1"),
    },
    Row {
        written: "fixed<int<0..=8193>, frac: 13>",
        lo: 0,
        hi: 8193,
        f: 13,
        value_lo: Some("0"),
        value_hi: Some("1.0001220703125"),
    },
    // a point is legal: `lo <= hi`
    Row {
        written: "fixed<int<5..=5>, frac: 13>",
        lo: 5,
        hi: 5,
        f: 13,
        value_lo: Some("0.0006103515625"),
        value_hi: Some("0.0006103515625"),
    },
    // the two bounds of the 32-bit signed body word; the high bound is 2147483647 / 2^30
    Row {
        written: "fixed<int<-2147483648..=2147483647>, frac: 30>",
        lo: -2_147_483_648,
        hi: 2_147_483_647,
        f: 30,
        value_lo: Some("-2"),
        value_hi: None,
    },
    // f = 31 is the top of the scale range, as `fixed<i16, frac: 31>` is
    Row {
        written: "fixed<int<0..=1>, frac: 31>",
        lo: 0,
        hi: 1,
        f: 31,
        value_lo: Some("0"),
        value_hi: None,
    },
    // f = 0 is a whole-number interval
    Row {
        written: "fixed<int<0..=7>, frac: 0>",
        lo: 0,
        hi: 7,
        f: 0,
        value_lo: Some("0"),
        value_hi: Some("7"),
    },
    // `_` separators, as `int<a..=b>` reads them
    Row {
        written: "fixed<int<0..=8_192>, frac: 13>",
        lo: 0,
        hi: 8192,
        f: 13,
        value_lo: Some("0"),
        value_hi: Some("1"),
    },
];

/// Spellings that are not read. Each is refused; none is widened to fit.
const REFUSE: [&str; 24] = [
    // the body computes in 32 signed bits: `0..=u32::MAX` is a `state` / `let` `int<a..=b>` only
    "fixed<int<0..=4294967295>, frac: 13>",
    "fixed<int<0..=2147483648>, frac: 13>",
    "fixed<int<-2147483649..=0>, frac: 13>",
    // a scale outside 0..=31
    "fixed<int<0..=1>, frac: 32>",
    "fixed<int<0..=1>, frac: -1>",
    "fixed<int<0..=1>, frac: 1.5>",
    "fixed<int<0..=1>, frac: +13>",
    "fixed<int<0..=1>, >",
    "fixed<int<0..=1>>",
    // an empty interval
    "fixed<int<2..=1>, frac: 13>",
    // a bound that is not a whole number
    "fixed<int<0..=1.5>, frac: 13>",
    "fixed<int<0.5..=1>, frac: 13>",
    "fixed<int<0x10..=20>, frac: 13>",
    "fixed<int<+0..=1>, frac: 13>",
    // separators only between digits
    "fixed<int<_0..=1>, frac: 13>",
    "fixed<int<0..=1_>, frac: 13>",
    "fixed<int<0..=1__0>, frac: 13>",
    // a half-written range
    "fixed<int<0..>, frac: 13>",
    "fixed<int<..=1>, frac: 13>",
    "fixed<int<>, 13>",
    "fixed<int<0..=1, 13>",
    "fixed<int<0..=1>, 13, 2>",
    // no nesting, no other word in the repr slot
    "fixed<fixed<int<0..=1>, frac: 2>, 13>",
    "fixed<uint<0..=1>, 13>",
];

#[test]
fn the_reader_table_is_exact_in_a_fn() {
    for row in &ACCEPT {
        let got = identity(row.written)
            .unwrap_or_else(|| panic!("{}: not read (summary is none)", row.written));
        let den = 1i128 << row.f;
        assert_eq!(
            got,
            (i128::from(row.lo), i128::from(row.hi), 1, den),
            "{}",
            row.written
        );
        if let Some(v) = row.value_lo {
            assert!(equals_decimal(got.0, den, v), "{}: low {v}", row.written);
        }
        if let Some(v) = row.value_hi {
            assert!(equals_decimal(got.1, den, v), "{}: high {v}", row.written);
        }
    }
    // the two high bounds that are not short decimals, as exact ratios
    assert_eq!(
        identity("fixed<int<-2147483648..=2147483647>, frac: 30>"),
        Some((-2_147_483_648, 2_147_483_647, 1, 1 << 30))
    );
    assert_eq!(
        identity("fixed<int<0..=1>, frac: 31>"),
        Some((0, 1, 1, 1 << 31))
    );
}

#[test]
fn whitespace_does_not_change_the_read() {
    let want = identity("fixed<int<0..=8192>, frac: 13>");
    assert!(want.is_some());
    for spelled in [
        "fixed<int<0..=8192>, frac: 13>",
        "fixed<int<0..=8192>, frac: 13>",
        "fixed<int<0..=8_192>, frac: 13>",
        "fixed <int < 0..=8192 >, 13>",
    ] {
        assert_eq!(identity(spelled), want, "{spelled}");
    }
}

#[test]
fn every_other_spelling_is_refused_in_a_fn() {
    for text in REFUSE {
        assert_eq!(identity(text), None, "{text} must not be read");
    }
}

#[test]
fn the_reader_table_is_read_by_a_task_state() {
    for row in &ACCEPT {
        // the initial value is the low bound, written as the exact decimal of `lo / 2^f`
        let lit = row.value_lo.expect("every row states its low bound");
        let items = ok(&format!(
            "task blink(led: Pin[Output]) {{ static s: {} = {lit}; static on: bool = false; led.set(on); }}",
            row.written
        ));
        let st = &items.tasks[0].states[0];
        assert_eq!(st.ty, num(row.lo, row.hi, row.f), "{}", row.written);
        assert_eq!(st.init, row.lo, "{}", row.written);
    }
}

#[test]
fn every_other_spelling_is_refused_by_a_task_state() {
    for text in REFUSE {
        let got = with_task(&format!(
            "task blink(led: Pin[Output]) {{ static s: {text} = 0; static on: bool = false; led.set(on); }}"
        ));
        assert!(got.is_err(), "{text} must not be read: {got:?}");
    }
}

// ---------------------------------------------------------------- the five positions

#[test]
fn a_fn_parameter_and_result_carry_the_interval() {
    // case 1 of the brief: parameter, result, `return x`
    let got = identity("fixed<int<0..=8192>, frac: 13>").expect("read");
    assert_eq!(got, (0, 8192, 1, 8192));
    assert!(equals_decimal(0, 8192, "0") && equals_decimal(8192, 8192, "1"));
}

#[test]
fn a_fn_let_carries_the_interval() {
    let src = "fn f(x: fixed<int<0..=8192>, frac: 13>) -> fixed<int<0..=8192>, frac: 13> \
               { let y: fixed<int<0..=8192>, frac: 13> = x; return y; }";
    let r = run(src, "f");
    let f = r.summary.unwrap_or_else(|| panic!("{:?}", r.diags));
    let f = &f.fields[0];
    assert_eq!((f.lo, f.hi), (0, 8192));
}

#[test]
fn a_fn_let_of_a_wider_interval_is_r25001() {
    // a wider interval into it is a narrowing: R25001, nothing is widened to fit
    let src = "fn f(x: fixed<i16, frac: 13>) -> fixed<int<0..=8192>, frac: 13> \
               { let y: fixed<int<0..=8192>, frac: 13> = x; return y; }";
    assert_eq!(codes_of(&run(src, "f")), ["R25001"]);
}

#[test]
fn a_fn_to_target_gives_exactly_the_written_interval() {
    // case 2 of the brief: a `fixed<i16, frac: 13>` result, `.sat` into 0..=8192
    let src = "fn f(x: fixed<i16, frac: 13>) -> fixed<int<0..=8192>, frac: 13> \
               { return x.to(fixed<int<0..=8192>, frac: 13>, .round, .sat); }";
    let r = run(src, "f");
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    let f = &s.fields[0];
    assert_eq!((f.lo, f.hi, f.scale.num, f.scale.den), (0, 8192, 1, 8192));
}

#[test]
fn a_fn_to_target_without_a_range_word_is_r25001() {
    // without a range word the input -32768..=32767 does not fit: R25001 (existing)
    let src = "fn f(x: fixed<i16, frac: 13>) -> fixed<int<0..=8192>, frac: 13> \
               { return x.to(fixed<int<0..=8192>, frac: 13>, .round); }";
    assert_eq!(codes_of(&run(src, "f")), ["R25001"]);
}

#[test]
fn a_task_state_stores_the_exact_mantissa_of_its_literal() {
    for (lit, mantissa) in [("0", 0), ("0.5", 4096), ("1", 8192), ("0.0001220703125", 1)] {
        let items = ok(&format!(
            "task blink(led: Pin[Output]) {{ static s: fixed<int<0..=8192>, frac: 13> = {lit}; \
             static on: bool = false; led.set(on); }}"
        ));
        let st = &items.tasks[0].states[0];
        assert_eq!(st.ty, num(0, 8192, 13), "{lit}");
        assert_eq!(st.init, mantissa, "{lit}");
    }
    // one count over and one count under are not the type's values: never clamped
    for lit in ["1.0001220703125", "-0.0001220703125", "2"] {
        let c = codes(with_task(&format!(
            "task blink(led: Pin[Output]) {{ static s: fixed<int<0..=8192>, frac: 13> = {lit}; \
             static on: bool = false; led.set(on); }}"
        )));
        assert_eq!(c, ["R25001"], "{lit}");
    }
}

#[test]
fn a_task_to_target_and_let_carry_the_interval() {
    let items = ok(
        "task blink(led: Pin[Output]) { static x: fixed<i16, frac: 13> = 0; static y: fixed<int<0..=8192>, frac: 13> = 0; \
         static on: bool = false; let r = x.to(fixed<int<0..=8192>, frac: 13>, .round, .sat); y = r; \
         led.set(on); }",
    );
    let t = &items.tasks[0];
    assert_eq!(t.locals[0].ty, num(0, 8192, 13));
    let Stmt::Let { value, .. } = &t.body[0] else {
        panic!("let first: {:?}", t.body)
    };
    let Expr::Conv {
        from, to, range, ..
    } = value
    else {
        panic!("conversion, got {value:?}")
    };
    assert_eq!((from.lo, from.hi, from.frac), (-32768, 32767, 13));
    assert_eq!((to.lo, to.hi, to.frac, to.dec), (0, 8192, 13, 0));
    assert_eq!(*range, Some(RangeMode::Sat));
}

#[test]
fn a_task_to_target_without_a_range_word_is_r25001() {
    // without the range word: R25001, as for any narrowing
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static x: fixed<i16, frac: 13> = 0; static on: bool = false; \
         let r = x.to(fixed<int<0..=8192>, frac: 13>, .round); led.set(on); }",
    ));
    assert_eq!(c, ["R25001"]);
}

#[test]
fn a_task_let_annotation_carries_the_interval() {
    let items = ok(
        "task blink(led: Pin[Output]) { static x: fixed<int<0..=100>, frac: 13> = 0; static on: bool = false; \
         let r: fixed<int<0..=8192>, frac: 13> = x; led.set(on); }",
    );
    assert_eq!(items.tasks[0].locals[0].ty, num(0, 8192, 13));
}

// ---------------------------------------------------------------- beside other types

#[test]
fn a_sum_beside_fixed_i16_at_one_scale_is_the_exact_interval_sum() {
    // 0..=8192 + -32768..=32767 = -32768..=40959, one scale, the existing engine
    let src = "fn f(x: fixed<int<0..=8192>, frac: 13>, y: fixed<i16, frac: 13>) \
               -> fixed<int<-32768..=40959>, frac: 13> { return x + y; }";
    let r = run(src, "f");
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    assert_eq!((s.fields[0].lo, s.fields[0].hi), (-32768, 40959));
}

#[test]
fn a_sum_one_count_short_on_the_high_side_is_r25001() {
    // one count short on the high side is a narrowing, so the sum is not narrower than that
    let src = "fn f(x: fixed<int<0..=8192>, frac: 13>, y: fixed<i16, frac: 13>) \
               -> fixed<int<-32768..=40958>, frac: 13> { return x + y; }";
    assert_eq!(codes_of(&run(src, "f")), ["R25001"]);
}

#[test]
fn a_sum_into_i16_needs_a_range_word() {
    // into i16 it needs a range word
    let src = "fn f(x: fixed<int<0..=8192>, frac: 13>, y: fixed<i16, frac: 13>) -> fixed<i16, frac: 13> \
               { return x + y; }";
    assert_eq!(codes_of(&run(src, "f")), ["R25001"]);
}

#[test]
fn a_sum_beside_another_scale_is_q25505_unchanged() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: fixed<int<0..=8192>, frac: 13> = 0; \
         static b: fixed<i16, frac: 12> = 0; static s: fixed<i32, frac: 13> = 0; static on: bool = false; \
         s = (a + b).to(fixed<i32, frac: 13>); led.set(on); }",
    ));
    assert_eq!(c, ["Q25505"]);
}

#[test]
#[ignore = "waits for Q25516 (D1 ticket C3 is not landed: no crate names the code yet)"]
fn a_pct_beside_the_ranged_fixed_is_q25516() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static p: pct<u8> = 10%; static q: fixed<int<0..=100>, frac: 2> = 0; \
         static on: bool = false; let r = p + q; led.set(on); }",
    ));
    assert_eq!(c, ["Q25516"]);
}

// ---------------------------------------------------------------- the conformance case

const CASE: &str = "conformance/lithos/R25001_narrowing_without_mode__fixed_int_range_target";

fn case_source(side: &str) -> String {
    String::from_utf8(read(&format!("{CASE}/{side}/src/main.qz"))).expect("utf-8")
}

/// The case sources are the blinky firmware with the task replaced: a drift of the base program
/// would make the case test something else.
#[test]
fn the_case_sides_are_blinky_with_one_task() {
    let base = String::from_utf8(read(BLINKY)).expect("utf-8");
    for side in ["accept", "refuse"] {
        let src = case_source(side);
        let rest: Vec<&str> = base
            .lines()
            .filter(|l| !l.starts_with("task blink"))
            .collect();
        for line in rest {
            assert!(src.contains(line), "{side}: lost the line `{line}`");
        }
    }
}

#[test]
fn the_case_accepts_with_a_range_word_and_refuses_without() {
    let (facts, board) = world();
    let src = case_source("accept");
    let files = [File {
        path: "src/main.qz",
        bytes: src.as_bytes(),
    }];
    let items = check_program(&Symbol::new("blinky"), &files, &board, &facts)
        .unwrap_or_else(|e| panic!("accept side: {e:?}"))
        .items;
    let Stmt::Assign { value, .. } = &items.tasks[0].body[0] else {
        panic!("assign first")
    };
    let Expr::Conv { to, .. } = value else {
        panic!("conversion, got {value:?}")
    };
    assert_eq!((to.lo, to.hi, to.frac), (0, 8192, 13));

    let src = case_source("refuse");
    let files = [File {
        path: "src/main.qz",
        bytes: src.as_bytes(),
    }];
    let Err(FrontFailure::User(ds)) = check_program(&Symbol::new("blinky"), &files, &board, &facts)
    else {
        panic!("the refuse side must give findings")
    };
    assert_eq!(ds.len(), 1, "{ds:?}");
    let json = regolith_diag::render_json(&ds[0], regolith_diag::Registry::builtin())
        .expect("a registered code");
    assert_eq!(json["code"], "R25001");
    let span = &json["span"];
    assert_eq!(
        (
            span["file"].as_str().unwrap_or_default(),
            span["line"].as_u64(),
            span["col"].as_u64()
        ),
        ("src/main.qz", Some(24), Some(9))
    );
}

// ---------------------------------------------------------------- the `frac:` label (R3-1)

/// `fixed<repr, f>` and `fixed<repr, frac: f>`: the two spellings of one type.
const SPELLINGS: [(&str, &str); 2] = [
    ("fixed<i16, frac: 11>", "fixed<i16, frac: 11>"),
    (
        "fixed<int<0..=8192>, frac: 13>",
        "fixed<int<0..=8192>, frac: 13>",
    ),
];

#[test]
fn frac_label_is_the_same_type() {
    for (plain, labelled) in SPELLINGS {
        // a fn parameter and result
        assert!(identity(labelled).is_some(), "{labelled}");
        assert_eq!(identity(labelled), identity(plain), "{labelled}");
        // a fn let and a fn `.to(..)` target
        let fn_src = |t: &str| {
            let src = format!(
                "fn f(x: fixed<i16, frac: 13>) -> {t} {{ let y: {t} = x.to({t}, .round, .sat); return y; }}"
            );
            let r = run(&src, "f");
            r.summary
                .map(|s| (s.fields[0].lo, s.fields[0].hi, s.fields[0].scale))
        };
        assert_eq!(fn_src(labelled), fn_src(plain), "{labelled}");
        // a task: a static, a let and a `.to(..)` target
        let task = |t: &str| {
            with_task(&format!(
                "task blink(led: Pin[Output]) {{ static x: fixed<i16, frac: 13> = 0; static s: {t} = 0; \
                 static on: bool = false; let r: {t} = x.to({t}, .round, .sat); s = r; led.set(on); }}"
            ))
            .map(|i| (i.tasks[0].states[1].ty, i.tasks[0].locals[0].ty, i.tasks[0].body.clone()))
        };
        let got = task(labelled).unwrap_or_else(|e| panic!("{labelled}: {e:?}"));
        assert_eq!(got.0, task(plain).expect("plain").0, "{labelled}");
        assert_eq!(got.1, got.0, "{labelled}");
        // a layout field
        let layout = |t: &str| {
            with_task(&format!("{BLINK_TASK}\nlayout L {{ a: {t}, b: {t} }}")).map(|i| {
                i.layouts[0]
                    .fields
                    .iter()
                    .map(|f| f.ty.clone())
                    .collect::<Vec<_>>()
            })
        };
        let lay = layout(labelled).unwrap_or_else(|e| panic!("{labelled}: {e:?}"));
        assert_eq!(lay, layout(plain).expect("plain"), "{labelled}");
    }
}

#[test]
fn frac_label_is_refused_when_malformed() {
    for t in [
        "fixed<i16, frac: >",
        "fixed<i16, frac: frac 11>",
        "fixed<i16, frac: -1>",
        "fixed<i16, frac: 32>",
        "fixed<i16, frac: frac: 11>",
        "fixed<i16, dec: 11>",
        "fixed<i16, frac: Frac: 11>",
    ] {
        let src = format!("fn f(x: {t}) -> {t} {{ return x; }}");
        assert!(run(&src, "f").summary.is_none(), "{t}");
        let got = with_task(&format!(
            "task blink(led: Pin[Output]) {{ static s: {t} = 0; static on: bool = false; led.set(on); }}"
        ));
        assert!(got.is_err(), "{t}: {got:?}");
    }
}

// ---------------------------------------------------------------- the fraction fits the width (R3-2)

/// 1-based line and column of byte offset `at` in `src`, as a printed span counts them (columns in
/// characters).
fn line_col(src: &str, at: usize) -> (usize, usize) {
    let head = &src[..at];
    let line = head.matches('\n').count() + 1;
    let col = head.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, col)
}

/// The findings of a task that holds `static s: <ty> = 0;` as one text, with the place of `ty`.
fn static_findings(ty: &str) -> (Vec<String>, (usize, usize)) {
    let task = format!(
        "task blink(led: Pin[Output]) {{ static s: {ty} = 0; static on: bool = false; led.set(on); }}"
    );
    let src = String::from_utf8(read(BLINKY))
        .expect("utf-8")
        .replace(BLINK_TASK, &task);
    let at = src.find(&format!(": {ty} = 0;")).expect("the type") + 2;
    let place = line_col(&src, at);
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    let got = check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items);
    match got {
        Err(FrontFailure::User(ds)) => (ds.iter().map(|d| format!("{d:?}")).collect(), place),
        Ok(_) => (Vec::new(), place),
        other => panic!("{ty}: {other:?}"),
    }
}

/// `(written, fits)`: the edge of every width, both spellings.
const FITS: [(&str, bool); 16] = [
    ("fixed<i16, frac: 15>", true),
    ("fixed<i16, frac: 16>", false),
    ("fixed<u16, frac: 16>", true),
    ("fixed<u16, frac: 17>", false),
    ("fixed<i32, frac: 31>", true),
    ("fixed<i32, frac: 32>", false),
    ("fixed<i8, frac: 7>", true),
    ("fixed<i8, frac: 8>", false),
    ("fixed<u8, frac: 8>", true),
    ("fixed<u8, frac: 9>", false),
    ("fixed<i16, frac: 15>", true),
    ("fixed<i16, frac: 16>", false),
    ("fixed<u16, frac: 16>", true),
    ("fixed<u16, frac: 17>", false),
    ("fixed<int<0..=8192>, frac: 31>", true),
    ("fixed<int<0..=8192>, frac: 31>", true),
];

#[test]
fn fraction_bits_fit_the_width() {
    for (ty, fits) in FITS {
        // a task static: R10201 at the start of the type where it does not fit
        let (found, place) = static_findings(ty);
        // a fn parameter and result
        let src = format!("fn f(x: {ty}) -> {ty} {{ return x; }}");
        let r = run(&src, "f");
        if fits {
            assert!(found.is_empty(), "{ty}: {found:?}");
            assert!(r.summary.is_some(), "{ty}: {:?}", r.diags);
        } else {
            let (line, col) = place;
            assert_eq!(found.len(), 1, "{ty}: {found:?}");
            assert!(
                found[0].contains("letter: R, stage: 1, family: 2, seq: 1"),
                "{ty}: {found:?}"
            );
            assert!(
                found[0].contains(&format!("line: {line}"))
                    && found[0].contains(&format!("col: {col}")),
                "{ty}: want {place:?} in {found:?}"
            );
            assert!(r.summary.is_none(), "{ty}");
        }
    }
}

#[test]
fn a_fraction_that_does_not_fit_is_r10201_in_every_position() {
    for ty in [
        "fixed<i16, frac: 16>",
        "fixed<u16, frac: 17>",
        "fixed<i32, frac: 32>",
    ] {
        // a fn signature: the finding is the signature's, not an unsupported form
        let src = format!("fn f(x: A<{ty}>) -> A<{ty}> {{ return x; }}");
        let items = with_task(&format!("{BLINK_TASK}\n{src}"));
        assert_eq!(codes(items), ["R10201"], "{ty}");
        // a layout field
        let items = with_task(&format!("{BLINK_TASK}\nlayout L {{ a: {ty} }}"));
        assert_eq!(codes(items), ["R10201"], "{ty}");
        // a task let and a `.to(..)` target
        let items = with_task(&format!(
            "task blink(led: Pin[Output]) {{ static x: fixed<i16, frac: 13> = 0; static on: bool = false; \
             let r: {ty} = x.to({ty}, .round, .sat); led.set(on); }}"
        ));
        assert!(codes(items).iter().all(|c| c == "R10201"), "{ty}");
    }
}

// ---------------------------------------------------------------- wide stored integers (R3-5)

const U32_TOP: i128 = (1 << 32) - 1;
const I64_LO: i128 = -(1 << 63);
const I64_HI: i128 = (1 << 63) - 1;
const U64_TOP: i128 = (1 << 64) - 1;

#[test]
fn wide_stored_integers_are_read_by_a_fn() {
    // the range of `fixed<iW, frac: n>` and `fixed<uW, frac: n>` at W = 32 and 64 (quartzite 8.1.1)
    assert_eq!(
        identity("fixed<u32, frac: 32>"),
        Some((0, U32_TOP, 1, 1 << 32))
    );
    assert_eq!(
        identity("fixed<i64, frac: 40>"),
        Some((I64_LO, I64_HI, 1, 1 << 40))
    );
    assert_eq!(
        identity("fixed<u64, frac: 64>"),
        Some((0, U64_TOP, 1, 1 << 64))
    );
}

#[test]
fn wide_stored_integers_refuse_a_fraction_past_the_width() {
    // signed n <= W - 1, unsigned n <= W, W <= 64: one bit over is refused, never clamped
    for text in [
        "fixed<u32, frac: 33>",
        "fixed<i64, frac: 64>",
        "fixed<u64, frac: 65>",
    ] {
        assert_eq!(identity(text), None, "{text} must not be read");
    }
}

#[test]
fn wide_stored_integers_add_in_a_fn() {
    let sum = "fn f(a: fixed<u32, frac: 32>, b: fixed<u32, frac: 32>) -> fixed<u64, frac: 32> \
               { return (a + b).to(fixed<u64, frac: 32>, .round, .sat); }";
    let r = run(sum, "f");
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    let f = &s.fields[0];
    assert_eq!((f.lo, f.hi, f.scale.den), (0, 2 * U32_TOP, 1 << 32));
}

#[test]
fn wide_stored_integers_convert_to_a_finer_scale_in_a_fn() {
    let up = "fn f(a: fixed<u32, frac: 32>) -> fixed<i64, frac: 40> \
              { return a.to(fixed<i64, frac: 40>, .round, .sat); }";
    let r = run(up, "f");
    let s = r
        .summary
        .unwrap_or_else(|| panic!("{:?} {:?}", r.diags, r.not_built));
    let f = &s.fields[0];
    assert_eq!((f.lo, f.hi, f.scale.den), (0, U32_TOP * 256, 1 << 40));
}

#[test]
fn wide_stored_integers_sum_past_64_bits_is_r25101() {
    // two `i64` sum to 65 bits: R25101 intermediate_over_64
    let over = "fn f(a: fixed<i64, frac: 40>, b: fixed<i64, frac: 40>) -> fixed<i64, frac: 40> \
                { return (a + b).to(fixed<i64, frac: 40>, .round, .sat); }";
    assert_eq!(codes_of(&run(over, "f")), ["R25101"]);
}

#[test]
fn wide_stored_integers_are_read_by_a_task_state() {
    for (ty, lo, hi, f) in [
        ("fixed<u32, frac: 32>", 0, i64::from(u32::MAX), 32),
        ("fixed<i64, frac: 40>", i64::MIN, i64::MAX, 40),
    ] {
        let items = ok(&format!(
            "task blink(led: Pin[Output]) {{ static s: {ty} = 0; static on: bool = false; led.set(on); }}"
        ));
        let want = num(lo, hi, f);
        assert!(
            format!("{items:?}").contains(&format!("{want:?}")),
            "{ty}: {items:?}"
        );
    }
}

#[test]
fn wide_stored_integers_past_i64_are_not_built_in_a_task() {
    // `fixed<u64, frac: 64>` has a mantissa past `Num`: a refusal as not built, never narrowed
    let got = with_task(
        "task blink(led: Pin[Output]) { static s: fixed<u64, frac: 64> = 0; static on: bool = false; led.set(on); }",
    );
    assert!(
        matches!(
            got,
            Err(FrontFailure::Defect(
                quartzite_front::FrontDefect::UnsupportedAt(_)
            ))
        ),
        "{got:?}"
    );
}
