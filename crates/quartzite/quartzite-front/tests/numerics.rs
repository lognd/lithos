//! Task bodies with numbers (slice 3 W4): integer and `fixed` states, `let`, `if`/`else`, the
//! exact operators, comparisons, `.to(T, ..)` and the findings of lithos 7 and 8, through
//! `check_program` against the G474 fixture set.

use std::path::{Path, PathBuf};

use quartzite_front::{
    BinOp, Board, CmpOp, DivMode, Expr, FactDb, File, FrontFailure, Items, Num, RangeMode, Stmt,
    Ty, bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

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

fn codes(got: Result<Items, FrontFailure>) -> Vec<String> {
    match got {
        Err(FrontFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        other => panic!("want findings, got {other:?}"),
    }
}

fn ok(task: &str) -> Items {
    with_task(task).unwrap_or_else(|e| panic!("{task}: {e:?}"))
}

fn num(lo: i64, hi: i64, frac: u8) -> Ty {
    Ty::Num(Num {
        lo,
        hi,
        frac,
        dec: 0,
    })
}

#[test]
fn integer_and_fixed_states_carry_their_interval_and_scale() {
    let items = ok(
        "task blink(led: Pin[Output]) { static n: u8 = 7; static g: fixed<i16, frac: 11> = -1.5; \
                    static on: bool = true; led.set(on); }",
    );
    let st = &items.tasks[0].states;
    assert_eq!((st[0].ty, st[0].init), (num(0, 255, 0), 7));
    assert_eq!((st[1].ty, st[1].init), (num(-32768, 32767, 11), -3072));
    assert_eq!((st[2].ty, st[2].init), (Ty::Bool, 1));
}

#[test]
fn let_if_else_and_exact_operators_are_read_typed() {
    let items = ok(
        "task blink(led: Pin[Output]) { static n: u8 = 0; static on: bool = false; \
                    let m = n + 1; \
                    if m > 3 { on = true; } else if m == 0 { on = false; } else { on = not on; } \
                    led.set(on); }",
    );
    let t = &items.tasks[0];
    assert_eq!(t.locals.len(), 1);
    assert_eq!(t.locals[0].ty, num(1, 256, 0));
    let Stmt::Let { local, value, .. } = &t.body[0] else {
        panic!("let first: {:?}", t.body)
    };
    assert_eq!(*local, 0);
    assert_eq!(
        value,
        &Expr::Bin(
            BinOp::Add,
            Box::new(Expr::State(0)),
            Box::new(Expr::Const(1))
        )
    );
    let Stmt::If {
        cond, then, els, ..
    } = &t.body[1]
    else {
        panic!("if second")
    };
    assert_eq!(
        cond,
        &Expr::Cmp(
            CmpOp::Gt,
            Box::new(Expr::Local(0)),
            Box::new(Expr::Const(3))
        )
    );
    assert_eq!(then.len(), 1);
    assert!(matches!(els.as_slice(), [Stmt::If { .. }]));
}

#[test]
fn multiply_adds_scales() {
    // 4 * 3 fixed multiply: scales add, so the product is not a store into scale 11.
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: fixed<i16, frac: 11> = 0; static on: bool = false; \
         a = a * a; led.set(on); }",
    ));
    assert_eq!(c, ["R25009"]);
}

#[test]
fn a_widening_store_is_a_narrowing_without_mode() {
    // the sum of two u8 is one bit wider than a u8
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static n: u8 = 0; static on: bool = false; \
         n = n + n; led.set(on); }",
    ));
    assert_eq!(c, ["R25001"]);
}

#[test]
fn a_written_mode_makes_the_narrowing_a_conversion() {
    let items = ok(
        "task blink(led: Pin[Output]) { static n: u8 = 0; static on: bool = false; \
                    n = (n + n).to(u8, .wrap); led.set(on); }",
    );
    let Stmt::Assign { value, .. } = &items.tasks[0].body[0] else {
        panic!("assign")
    };
    let Expr::Conv {
        from,
        to,
        range,
        round,
        ..
    } = value
    else {
        panic!("conversion, got {value:?}")
    };
    assert_eq!((from.lo, from.hi, to.hi), (0, 510, 255));
    assert_eq!((*range, *round), (Some(RangeMode::Wrap), None));
}

#[test]
fn mixed_scales_in_one_operation_are_q25505() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: fixed<i16, frac: 11> = 0; static b: fixed<i16, frac: 15> = 0; \
         static s: fixed<i32, frac: 15> = 0; static on: bool = false; s = (a + b).to(fixed<i32, frac: 15>); \
         led.set(on); }",
    ));
    assert_eq!(c, ["Q25505"]);
    // each operand written at the common scale is accepted
    ok(
        "task blink(led: Pin[Output]) { static a: fixed<i16, frac: 11> = 0; static b: fixed<i16, frac: 15> = 0; \
        static s: fixed<i32, frac: 15> = 0; static on: bool = false; \
        s = a.to(fixed<i32, frac: 15>) + b.to(fixed<i32, frac: 15>); led.set(on); }",
    );
}

#[test]
fn a_coarser_scale_needs_a_rounding_word() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: fixed<i32, frac: 15> = 0; static s: fixed<i16, frac: 11> = 0; \
         static on: bool = false; s = a.to(fixed<i16, frac: 11>); led.set(on); }",
    ));
    assert_eq!(c, ["R25009"]);
    ok(
        "task blink(led: Pin[Output]) { static a: fixed<i32, frac: 15> = 0; static s: fixed<i16, frac: 11> = 0; \
        static on: bool = false; s = a.to(fixed<i16, frac: 11>, .round, .sat); led.set(on); }",
    );
}

#[test]
fn a_fixed_literal_must_be_exact() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static s: fixed<i16, frac: 4> = 0.1; static on: bool = false; \
         led.set(on); }",
    ));
    assert_eq!(c, ["R25009"]);
}

#[test]
fn a_bool_where_a_number_is_expected_is_a_kind_mismatch() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static n: u8 = 0; static on: bool = false; \
         n = on + 1; led.set(on); }",
    ));
    assert_eq!(c, ["R25301"]);
}

#[test]
fn a_number_where_the_condition_is_expected_is_a_kind_mismatch() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static n: u8 = 0; static on: bool = false; \
         if n { on = true; } led.set(on); }",
    ));
    assert_eq!(c, ["R25301"]);
}

#[test]
fn a_let_is_visible_to_its_block_only() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static on: bool = false; \
         if on { let k = 1; } on = k > 0; led.set(on); }",
    ));
    assert_eq!(c, ["R20201"]);
}

#[test]
fn a_state_of_an_aggregate_type_is_zero_initialised_and_read_by_its_type() {
    use quartzite_front::DeclTy;
    let items = ok("task blink(led: Pin[Output]) { static on: bool = false; \
         static st: PidState<V<fixed<i16, frac: 11>>> = .zero; led.set(on); }");
    let t = &items.tasks[0];
    assert_eq!(t.states.len(), 1, "the scalar state is unchanged");
    assert_eq!(t.aggregates.len(), 1);
    let v = DeclTy::Quantity {
        unit: Symbol::new("V"),
        repr: num(-32768, 32767, 11),
    };
    assert_eq!(t.aggregates[0].name, Symbol::new("st"));
    assert_eq!(
        t.aggregates[0].ty,
        DeclTy::Named {
            name: Symbol::new("PidState"),
            args: vec![v]
        }
    );
}

#[test]
fn an_aggregate_type_outside_the_declared_names_is_not_built() {
    let got = with_task(
        "task blink(led: Pin[Output]) { static on: bool = false; static s: Mystery<u8> = .zero; \
         led.set(on); }",
    );
    let Err(FrontFailure::Defect(d)) = got else {
        panic!("want a refusal: {got:?}")
    };
    assert!(format!("{d:?}").contains("Mystery"), "{d:?}");
}

// ---------------------------------------------------------------------------------------------
// Division and modulo (lithos 3.1; decision D9): `/_ /^ /~` are the division family, `%` floor
// modulo. The result bound is the exact interval of the quotient; a divisor that may be zero is
// `Q45301 divisor_may_be_zero`, and a bare `/` at runtime is `Q25304 int_runtime_slash`.

/// The one local `q` of a task that reads `q` from `let q = <expr>;` with `a: i16` in scope.
fn quotient(expr: &str) -> (Ty, Expr) {
    let items = ok(&format!(
        "task blink(led: Pin[Output]) {{ static a: i16 = 0; static d: u8 = 1; static on: bool = false; \
         let q = {expr}; led.set(on); }}"
    ));
    let t = &items.tasks[0];
    let Stmt::Let { value, .. } = &t.body[0] else {
        panic!("let first")
    };
    (t.locals[0].ty, value.clone())
}

fn div(mode: DivMode, a: Expr, b: Expr, shift: u8) -> Expr {
    Expr::Div {
        mode,
        num: Box::new(a),
        den: Box::new(b),
        shift,
    }
}

#[test]
fn floor_division_by_a_literal_has_an_exact_result_bound() {
    // a in -32768..=32767 over 3: floor -10923..=10922, ceil -10922..=10923, nearest
    // (ties away from zero) -10923..=10922
    let (ty, e) = quotient("a /_ 3");
    assert_eq!(ty, num(-10923, 10922, 0));
    assert_eq!(e, div(DivMode::Floor, Expr::State(0), Expr::Const(3), 0));
}

#[test]
fn ceil_division_by_a_literal_has_an_exact_result_bound() {
    let (ty, e) = quotient("a /^ 3");
    assert_eq!(ty, num(-10922, 10923, 0));
    assert_eq!(e, div(DivMode::Ceil, Expr::State(0), Expr::Const(3), 0));
}

#[test]
fn nearest_division_by_a_literal_has_an_exact_result_bound() {
    let (ty, _) = quotient("a /~ 3");
    assert_eq!(ty, num(-10923, 10922, 0));
}

#[test]
fn a_negative_divisor_flips_the_bound() {
    let (ty, _) = quotient("a /_ -2");
    assert_eq!(ty, num(-16384, 16384, 0));
}

#[test]
fn a_divisor_interval_without_zero_is_enough() {
    // d + 1 is 1..=256
    let (ty, _) = quotient("a /_ (d + 1)");
    assert_eq!(ty, num(-32768, 32767, 0));
}

#[test]
fn a_divisor_interval_without_zero_bounds_a_literal_dividend() {
    let (ty, _) = quotient("200 /_ (d + 1)");
    assert_eq!(ty, num(0, 200, 0));
}

#[test]
fn a_divisor_that_may_be_zero_is_q45301() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: i16 = 0; static d: u8 = 1; static on: bool = false; \
         let q = a /_ d; led.set(on); }",
    ));
    assert_eq!(c, ["Q45301"]);
}

#[test]
fn a_zero_literal_divisor_is_q45301() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: i16 = 0; static on: bool = false; \
         let q = a % 0; led.set(on); }",
    ));
    assert_eq!(c, ["Q45301"]);
}

#[test]
fn a_bare_slash_on_numbers_is_q25304() {
    let c = codes(with_task(
        "task blink(led: Pin[Output]) { static a: i16 = 0; static on: bool = false; \
         let q = a / 2; led.set(on); }",
    ));
    assert_eq!(c, ["Q25304"]);
}

#[test]
fn a_fixed_dividend_keeps_its_scale_and_shifts_by_the_divisors() {
    // x at scale 2^-8 over 1.5 (scale 2^-1, mantissa 3): (x << 1) /_ 3 at scale 2^-8
    let items = ok(
        "task blink(led: Pin[Output]) { static x: fixed<i16, frac: 8> = 0.5; \
         static on: bool = false; let d = 1.5; let q = x /_ d; led.set(on); }",
    );
    let t = &items.tasks[0];
    assert_eq!(t.locals[1].ty, num(-21846, 21844, 8));
    let Stmt::Let { value, .. } = &t.body[1] else {
        panic!("second let")
    };
    assert_eq!(
        value,
        &div(DivMode::Floor, Expr::State(0), Expr::Local(0), 1)
    );
}

#[test]
fn a_dividend_that_does_not_fit_32_bits_after_the_shift_is_not_built() {
    let got = with_task(
        "task blink(led: Pin[Output]) { static x: fixed<i32, frac: 15> = 0; static on: bool = false; \
         let d = 1.5; let q = x /_ d; led.set(on); }",
    );
    let Err(FrontFailure::Defect(d)) = got else {
        panic!("want a refusal: {got:?}")
    };
    assert!(format!("{d:?}").contains("32 bits"), "{d:?}");
}

#[test]
fn modulo_is_floor_modulo() {
    // a % 5: 0..=4 for every sign of a
    let (ty, e) = quotient("a % 5");
    assert_eq!(ty, num(0, 4, 0));
    assert_eq!(
        e,
        Expr::Rem(Box::new(Expr::State(0)), Box::new(Expr::Const(5)))
    );
}

#[test]
fn modulo_takes_the_divisor_signs_bound() {
    // a divisor 1..=256 gives 0..=255
    let (ty, _) = quotient("a % (d + 1)");
    assert_eq!(ty, num(0, 255, 0));
}

#[test]
fn modulo_by_a_negative_divisor_is_not_positive() {
    let (ty, _) = quotient("a % -5");
    assert_eq!(ty, num(-4, 0, 0));
}

#[test]
fn a_modulo_dividend_already_below_the_divisor_is_unchanged() {
    let (ty, _) = quotient("d % 300");
    assert_eq!(ty, num(0, 255, 0));
}

#[test]
fn literals_divide_at_read_time() {
    let (ty, e) = quotient("(7 /_ 2) + (-7 /_ 2)");
    assert_eq!(e, Expr::Const(-1));
    assert_eq!(ty, num(-1, -1, 0));
}

// ---------------------------------------------------------------------------------------------
// sqrt, sin, cos (lithos 14.5.4): integer kernels with a stated error.

#[test]
fn sin_and_cos_of_an_angle_are_q15_from_minus_one_to_one() {
    let items = ok(
        "task blink(led: Pin[Output]) { static t: rot2<u16> = 0; static on: bool = false; \
         let s = sin(t); let c = cos(t); led.set(on); }",
    );
    let t = &items.tasks[0];
    assert_eq!(t.locals[0].ty, num(-32768, 32768, 15));
    assert_eq!(t.locals[1].ty, num(-32768, 32768, 15));
}

#[test]
fn sin_of_something_that_is_not_an_angle_is_refused() {
    let got = with_task(
        "task blink(led: Pin[Output]) { static t: i16 = 0; static on: bool = false; \
         let s = sin(t); led.set(on); }",
    );
    assert!(matches!(got, Err(FrontFailure::Defect(_))), "{got:?}");
}

#[test]
fn sqrt_reads_at_the_finest_scale_the_32_bit_body_holds() {
    // u16 at scale 0: hi << 16 fits 32 bits, so scale 8; the root of 65535 is 255 at 2^-8
    let items = ok(
        "task blink(led: Pin[Output]) { static a: u16 = 0; static on: bool = false; \
         let r = sqrt(a); led.set(on); }",
    );
    assert_eq!(items.tasks[0].locals[0].ty, num(0, 65535, 8));
}

#[test]
fn sqrt_of_a_byte_reads_at_scale_12() {
    // u8 at scale 0 reads at scale 12: 255 << 24 fits, and the root of 255 is 65407 at 2^-12
    let items = ok(
        "task blink(led: Pin[Output]) { static a: u8 = 0; static on: bool = false; \
         let r = sqrt(a); led.set(on); }",
    );
    assert_eq!(items.tasks[0].locals[0].ty, num(0, 65407, 12));
}

#[test]
fn sqrt_of_a_possibly_negative_number_is_refused() {
    let got = with_task(
        "task blink(led: Pin[Output]) { static a: i16 = 0; static on: bool = false; \
         let r = sqrt(a); led.set(on); }",
    );
    assert!(matches!(got, Err(FrontFailure::Defect(_))), "{got:?}");
}

#[test]
fn sqrt_of_a_written_number_is_a_constant_at_2_pow_minus_24() {
    // floor(sqrt(3) * 2^24) = 29058990
    let items = ok("task blink(led: Pin[Output]) { static on: bool = false; \
         let r = sqrt(3); led.set(on); }");
    assert_eq!(items.tasks[0].locals[0].ty, num(29_058_990, 29_058_990, 24));
}

// ---------------------------------------------------------------- pct (N14-L491, N14-L492)

fn pct_ty() -> Ty {
    Ty::Num(Num {
        lo: 0,
        hi: 65535,
        frac: 0,
        dec: 4,
    })
}

fn body_of(stmts: &str) -> String {
    format!(
        "task blink(led: Pin[Output]) {{ static p: pct<u16> = 10%; static on: bool = false; {stmts} led.set(on); }}"
    )
}

#[test]
fn pct_u16_is_a_decimal_scaled_state() {
    let items = ok(&body_of(""));
    let st = &items.tasks[0].states;
    assert_eq!((st[0].ty, st[0].init), (pct_ty(), 1000));
}

#[derive(Debug, PartialEq, Eq)]
enum Out {
    Ok,
    Code(String),
    /// Refused by name as not built (`FrontFailure::Defect(UnsupportedAt)`).
    NotBuilt,
}

fn outcome(task: &str) -> Out {
    match with_task(task) {
        Ok(_) => Out::Ok,
        Err(FrontFailure::User(ds)) => {
            // R20201 (a name never read) follows any failed statement that reads it
            let ds: Vec<_> = ds
                .into_iter()
                .filter(|d| d.code().to_string() != "R20201")
                .collect();
            assert_eq!(
                ds.len(),
                1,
                "{task}: one finding, got {:?}",
                ds.iter()
                    .map(|d| format!("{} {:?}", d.code(), d))
                    .collect::<Vec<_>>()
            );
            Out::Code(ds[0].code().to_string())
        }
        Err(FrontFailure::Defect(d)) => {
            assert!(format!("{d:?}").contains("Unsupported"), "{task}: {d:?}");
            Out::NotBuilt
        }
    }
}

/// A type of the table: its text, mantissa interval and scale `(frac, dec)`.
struct T(&'static str, i64, i64, u32, u32);

const TYPES: [T; 17] = [
    T("u8", 0, 255, 0, 0),
    T("i8", -128, 127, 0, 0),
    T("u16", 0, 65535, 0, 0),
    T("i16", -32768, 32767, 0, 0),
    T("i32", -(1 << 31), (1 << 31) - 1, 0, 0),
    T("fixed<i16, frac: 13>", -32768, 32767, 13, 0),
    T("fixed<i16, frac: 15>", -32768, 32767, 15, 0),
    T("fixed<i32, frac: 31>", -(1 << 31), (1 << 31) - 1, 31, 0),
    T("pct<u16>", 0, 65535, 0, 4),
    // the ranged pct (Q11): the same scale, a narrower interval
    T("pct<u16, 0%..=100%>", 0, 10_000, 0, 4),
    T("Duty", 0, 10_000, 0, 4),
    T("pct<u16, 10%..=90%>", 1_000, 9_000, 0, 4),
    T("pct<u16, 0%..=655.35%>", 0, 65_535, 0, 4),
    // pct<u8> (N14-L491: one count is 1%, 100% = 100): another width, another scale
    T("pct<u8>", 0, 255, 0, 2),
    T("pct<u8, 0%..=100%>", 0, 100, 0, 2),
    T("pct<u8, 10%..=90%>", 10, 90, 0, 2),
    T("pct<u8, 0%..=255%>", 0, 255, 0, 2),
];

/// A state initial of the type that is in its interval: `0`, or the low bound of a ranged pct.
fn init_of(t: &T) -> String {
    if t.4 == 0 {
        "0".to_owned()
    } else if t.1 == 0 {
        "0%".to_owned()
    } else {
        // one count is 10^-(dec-2) percent
        let c = 10_i64.pow(t.4 - 2);
        let places = (t.4 - 2) as usize;
        if places == 0 {
            format!("{}%", t.1)
        } else {
            format!("{}.{:0places$}%", t.1 / c, t.1 % c)
        }
    }
}

fn den(t: &T) -> i128 {
    (1_i128 << t.3) * 10_i128.pow(t.4)
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn i32_has(lo: i128, hi: i128) -> bool {
    lo >= -(1_i128 << 31) && hi < (1_i128 << 31)
}

/// The table of section 8 over every pair of the types, `+ - < == *` and `.to`, as the spec row
/// of N14-L492 states it: same scale is exact, a different scale in `+ - compare` is `Q25505`, a
/// product multiplies the scales, `.to` multiplies by `a` and divides by `b` of the ratio in lowest
/// terms (`b` > 1 needs a rounding word, `R25009`), a range outside the target is `R25001`; no
/// pair has an implementation default.
#[test]
fn pct_pairs_follow_the_section_8_table() {
    let mut n = 0;
    for a in &TYPES {
        for b in &TYPES {
            if a.4 == 0 && b.4 == 0 {
                continue; // the pairs with no decimal scale are the existing section 8 tests
            }
            let decl = |ta: &T, tb: &T| {
                let (ia, ib) = (init_of(ta), init_of(tb));
                format!(
                    "task blink(led: Pin[Output]) {{ static a: {} = {ia}; static b: {} = {ib}; \
                     static on: bool = false; {{S}} led.set(on); }}",
                    ta.0, tb.0
                )
            };
            let task = |s: &str| decl(a, b).replace("{S}", s);
            let same = den(a) == den(b);
            for op in ["+", "-"] {
                let want = if same {
                    Out::Ok
                } else {
                    Out::Code("Q25505".to_owned())
                };
                assert_eq!(
                    outcome(&task(&format!("let r = a {op} b;"))),
                    want,
                    "{} {op} {}",
                    a.0,
                    b.0
                );
                n += 1;
            }
            for op in ["<", "=="] {
                let want = if same {
                    Out::Ok
                } else {
                    Out::Code("Q25505".to_owned())
                };
                assert_eq!(
                    outcome(&task(&format!("on = a {op} b;"))),
                    want,
                    "{} {op} {}",
                    a.0,
                    b.0
                );
                n += 1;
            }
            // product: corners must fit i32, or u32 when not negative
            let corners = [a.1, a.2].map(|x| [b.1, b.2].map(|y| i128::from(x) * i128::from(y)));
            let flat: Vec<i128> = corners.iter().flatten().copied().collect();
            let (plo, phi) = (
                flat.iter().min().copied().unwrap_or(0),
                flat.iter().max().copied().unwrap_or(0),
            );
            let fits = i32_has(plo, phi) || (plo >= 0 && phi <= i128::from(u32::MAX));
            let want = if a.3 + b.3 > 30 || !fits {
                Out::NotBuilt
            } else {
                Out::Ok
            };
            assert_eq!(outcome(&task("let r = a * b;")), want, "{} * {}", a.0, b.0);
            n += 1;
            // `.to(B)`: ratio st/sf in lowest terms is mul/div
            let (sf, st) = (den(a), den(b));
            let g = gcd(sf, st);
            let (mul, div) = (st / g, sf / g);
            let (ulo, uhi) = (i128::from(a.1) * mul, i128::from(a.2) * mul);
            let wide = !i32_has(ulo, uhi);
            let (lo, hi) = if div > 1 {
                (ulo.div_euclid(div), uhi.div_euclid(div))
            } else {
                (ulo, uhi)
            };
            let contained = lo >= i128::from(b.1) && hi <= i128::from(b.2);
            let ranged = |word: &str| {
                if div > 1 && word.is_empty() {
                    Out::Code("R25009".to_owned())
                } else if wide {
                    Out::NotBuilt
                } else if !contained && !word.contains("sat") {
                    Out::Code("R25001".to_owned())
                } else {
                    Out::Ok
                }
            };
            if a.4 > 0 || b.4 > 0 {
                for (word, text) in [
                    ("", ""),
                    ("round", ", .round"),
                    ("round sat", ", .round, .sat"),
                ] {
                    let got = outcome(&task(&format!("let r = a.to({}{text});", b.0)));
                    // a finer-to-coarser pair that is not whole-number exact is checked by `b` > 1
                    assert_eq!(got, ranged(word), "{}.to({}{text})", a.0, b.0);
                    n += 1;
                }
            }
        }
    }
    let dec = TYPES.iter().filter(|t| t.4 > 0).count();
    let pairs = TYPES.len() * TYPES.len() - (TYPES.len() - dec) * (TYPES.len() - dec);
    assert_eq!(n, 8 * pairs, "the table ran {n} cases");
}

fn local_ty(stmts: &str) -> Vec<Ty> {
    ok(&body_of(stmts)).tasks[0]
        .locals
        .iter()
        .map(|l| l.ty)
        .collect()
}

/// `69%`, `69.0%` and `69.00%` are one value at three written scales, three types (N14-L492).
#[test]
fn a_percent_literal_takes_its_written_scale() {
    let at = |m: i64, dec: u8| {
        Ty::Num(Num {
            lo: m,
            hi: m,
            frac: 0,
            dec,
        })
    };
    assert_eq!(
        local_ty("let a = 69%; let b = 69.0%; let c = 69.00%;"),
        [at(69, 2), at(690, 3), at(6900, 4)]
    );
    assert_ne!(at(69, 2), at(690, 3));
}

#[test]
fn percent_literals_into_pct_u16_are_exact_or_refused() {
    let one = |s: &str| outcome(&body_of(s));
    let code = |c: &str| Out::Code(c.to_owned());
    // the table: written text into pct<u16> (one count = 0.01%)
    for (text, want) in [
        ("69%", Out::Ok),
        ("69.0%", Out::Ok),
        ("69.00%", Out::Ok),
        ("69.005%", code("R25009")),
        ("0.01%", Out::Ok),
        ("0.001%", code("R25009")),
        ("655.35%", Out::Ok),
        ("655.36%", code("R25001")),
        ("100%", Out::Ok),
        ("69", code("Q25512")),
        ("0", code("Q25512")),
        ("0.69", code("Q25512")),
    ] {
        assert_eq!(
            one(&format!("let r: pct<u16> = {text}; on = r == 1%;")),
            want,
            "{text}"
        );
    }
    // `.to` with a rounding word takes the off-step constant to the nearest count (ties away)
    assert_eq!(
        one("let r = 69.005%.to(pct<u16>, .round); on = r == 69.01%;"),
        Out::Ok
    );
    assert_eq!(
        one("let r = 69.005%.to(pct<u16>); on = r == 1%;"),
        code("R25009")
    );
    assert_eq!(
        one("let r = 655.36%.to(pct<u16>, .round, .sat); on = r == 655.35%;"),
        Out::Ok
    );
    assert_eq!(
        one("let r = 655.36%.to(pct<u16>, .round); on = r == 1%;"),
        code("R25001")
    );
}

/// `pct<u8>` (one count is 1%, N14-L491): a written percent into it is exact or refused by name,
/// beside the same table of `pct<u16>` above.
#[test]
fn percent_literals_into_pct_u8_are_exact_or_refused() {
    let one = |s: &str| {
        outcome(&format!(
            "task blink(led: Pin[Output]) {{ static p: pct<u8> = 10%; static on: bool = false; {s} \
             led.set(on); }}"
        ))
    };
    let code = |c: &str| Out::Code(c.to_owned());
    for (text, want) in [
        ("69%", Out::Ok),
        ("69.0%", Out::Ok),
        ("69.00%", Out::Ok),
        ("69.5%", code("R25009")),
        ("0.01%", code("R25009")),
        ("255%", Out::Ok),
        ("256%", code("R25001")),
        ("100%", Out::Ok),
        ("69", code("Q25512")),
        ("0", code("Q25512")),
    ] {
        assert_eq!(
            one(&format!("let r: pct<u8> = {text}; on = r == 1%;")),
            want,
            "{text}"
        );
    }
    // the rounding word takes an off-step constant to the nearest count (ties away), `.sat` the range
    assert_eq!(
        one("let r = 69.5%.to(pct<u8>, .round); on = r == 70%;"),
        Out::Ok
    );
    assert_eq!(
        one("let r = 69.5%.to(pct<u8>); on = r == 1%;"),
        code("R25009")
    );
    assert_eq!(
        one("let r = 256%.to(pct<u8>, .round, .sat); on = r == 255%;"),
        Out::Ok
    );
    assert_eq!(
        one("let r = 256%.to(pct<u8>, .round); on = r == 1%;"),
        code("R25001")
    );
    // a ranged pct<u8> takes a constant inside its interval only
    assert_eq!(
        one("let r: pct<u8, 0%..=100%> = 100%; on = r == 1%;"),
        Out::Ok
    );
    assert_eq!(
        one("let r: pct<u8, 0%..=100%> = 101%; on = r == 1%;"),
        code("R25001")
    );
    // beside a pct<u16> the scales differ (1% and 0.01% a count): a bare mix is Q25505, `.to`
    // widens exactly (times 100) and narrows with a rounding word
    let two = |s: &str| {
        outcome(&format!(
            "task blink(led: Pin[Output]) {{ static p: pct<u8> = 10%; static q: pct<u16> = 10%; \
             static on: bool = false; {s} led.set(on); }}"
        ))
    };
    assert_eq!(two("let r = p + q;"), code("Q25505"));
    assert_eq!(two("on = p < q;"), code("Q25505"));
    assert_eq!(two("let r: pct<u16> = p;"), code("Q25505"));
    assert_eq!(two("let r = p.to(pct<u16>); on = r == q;"), Out::Ok);
    assert_eq!(two("let r = q.to(pct<u8>); on = r == p;"), code("R25009"));
    assert_eq!(
        two("let r = q.to(pct<u8>, .round, .sat); on = r == p;"),
        Out::Ok
    );
    // N14-L770: a store never changes a scale, either direction: Q25505, not R25009
    assert_eq!(two("let r: pct<u8> = q;"), code("Q25505"));
}

/// Written places are a type: a coarser `%` literal needs `.to`, a finer-or-equal one is exact.
#[test]
fn a_bound_percent_literal_converts_exactly_or_is_refused() {
    let one = |s: &str| outcome(&body_of(s));
    assert_eq!(
        one("let a = 69.00%; let r: pct<u16> = a; on = r == 1%;"),
        Out::Ok
    );
    assert_eq!(
        one("let a = 69%; let r: pct<u16> = a; on = r == 1%;"),
        Out::Code("Q25505".to_owned())
    );
    assert_eq!(
        one("let a = 69%; let r = a.to(pct<u16>); on = r == 1%;"),
        Out::Ok
    );
    assert_eq!(
        one("let a = 69.005%; let r = a.to(pct<u16>); on = r == 1%;"),
        Out::Code("R25009".to_owned())
    );
    assert_eq!(
        one("let a = 69.005%; let r = a.to(pct<u16>, .round); on = r == 1%;"),
        Out::Ok
    );
    // a literal beside a pct value adapts exactly; a product keeps the written scale
    assert_eq!(one("let r = p + 69%; on = r == 1%;"), Out::Ok);
    assert_eq!(
        one("let r = p + 0.001%; on = r == 1%;"),
        Out::Code("R25009".to_owned())
    );
    assert_eq!(one("let r = p * 50%; on = r == 1%;"), Out::Ok);
    assert_eq!(
        one("let r = p * 50%; on = r == p;"),
        Out::Code("Q25505".to_owned())
    );
    assert_eq!(
        one("let r = p + 5; on = r == 1%;"),
        Out::Code("Q25512".to_owned())
    );
    assert_eq!(
        one("let r = p + 10%; on = r < 5;"),
        Out::Code("Q25512".to_owned())
    );
}

/// N14-L769, N14-L771 (s08 8.1): `.to` from `pct<u8>` into `pct<u16>` is exact and fits; into
/// `Duty` it needs a range word (255 percent rescales to `25_500` counts, past `10_000`), no rounding word;
/// `.wrap`, `.trap` and `.check` on a pct are `Q25517`; `.sat` is built.
#[test]
fn pct_to_pct_widening_and_the_range_words() {
    let two = |s: &str| {
        outcome(&format!(
            "task blink(led: Pin[Output]) {{ static p: pct<u8> = 10%; static q: pct<u16> = 10%; \
             static on: bool = false; {s} led.set(on); }}"
        ))
    };
    let code = |c: &str| Out::Code(c.to_owned());
    assert_eq!(two("let r = p.to(pct<u16>); on = r == q;"), Out::Ok);
    assert_eq!(two("let r = p.to(Duty); on = r == q;"), code("R25001"));
    assert_eq!(two("let r = p.to(Duty, .sat); on = r == q;"), Out::Ok);
    assert_eq!(two("let r: Duty = p;"), code("Q25505"));
    for w in [".wrap", ".trap", ".check"] {
        assert_eq!(
            two(&format!("let r = p.to(pct<u16>, {w}); on = r == q;")),
            code("Q25517"),
            "{w}"
        );
        assert_eq!(
            two(&format!("let r = q.to(pct<u8>, .round, {w}); on = r == p;")),
            code("Q25517"),
            "{w}"
        );
    }
}

/// pct to a binary fixed type and back goes through `.to` with a rounding word; a bare mix is
/// `Q25505` (same rule as `fixed<i16, frac: 13>` beside `fixed<i16, frac: 15>`).
#[test]
fn pct_beside_fixed_follows_the_scale_rules() {
    let task = |s: &str| {
        outcome(&format!(
            "task blink(led: Pin[Output]) {{ static p: pct<u16> = 10%; static q: fixed<i16, frac: 13> = 0.5; \
             static on: bool = false; {s} led.set(on); }}"
        ))
    };
    let code = |c: &str| Out::Code(c.to_owned());
    assert_eq!(task("let r = p + q;"), code("Q25505"));
    assert_eq!(task("on = p < q;"), code("Q25505"));
    assert_eq!(task("let r = p.to(fixed<i16, frac: 13>);"), code("R25009"));
    assert_eq!(
        task("let r = p.to(fixed<i16, frac: 13>, .round);"),
        code("R25001")
    );
    assert_eq!(
        task("let r = p.to(fixed<i16, frac: 13>, .round, .sat); on = r == q;"),
        Out::Ok
    );
    assert_eq!(
        task("let r = q.to(pct<u16>, .round, .sat); on = r == p;"),
        Out::Ok
    );
    assert_eq!(task("let r: pct<u16> = q;"), code("Q25505"));
}

/// `pct` types refused by name or by code (N14-L492): widths that cannot hold 100%, junk widths
/// (`Q25511`), a valid width that is not built, and the interval parameter.
#[test]
fn pct_widths_are_refused_by_name() {
    let state = |t: &str| {
        outcome(&format!(
            "task blink(led: Pin[Output]) {{ static p: {t} = 0%; static on: bool = false; led.set(on); }}"
        ))
    };
    for n in 1..=6 {
        assert_eq!(
            state(&format!("pct<u{n}>")),
            Out::Code("Q25511".to_owned()),
            "u{n}"
        );
    }
    for n in 1..=7 {
        assert_eq!(
            state(&format!("pct<i{n}>")),
            Out::Code("Q25511".to_owned()),
            "i{n}"
        );
    }
    for t in [
        "pct<u0>",
        "pct<u1.5>",
        "pct<f32>",
        "pct<bool>",
        "pct<f64>",
        "pct<u65>",
        "pct",
    ] {
        assert_eq!(state(t), Out::Code("Q25511".to_owned()), "{t}");
    }
    for t in ["pct<u7>", "pct<i8>", "pct<i16>", "pct<u32>", "pct<u64>"] {
        assert_eq!(state(t), Out::NotBuilt, "{t}");
    }
    assert_eq!(state("pct<u16>"), Out::Ok);
    assert_eq!(state("pct<u8>"), Out::Ok);
}

/// The scale denominator `2^frac * 10^dec` of a table type.
fn scale_den(t: &T) -> u128 {
    (1u128 << t.3) * 10u128.pow(t.4)
}

/// Q11, the standing hard rule: every store between a decimal (`pct`) type and any other number
/// type, ranged or not, is exact or refused by name. Equal scales are an interval test (`Ok` or
/// R25001); a finer source is R25009 (it needs a rounding word, which a store has none of); a
/// coarser source is Q25505 (the scales differ and a store does not rescale).
#[test]
fn every_store_pair_with_a_ranged_pct_is_exact_or_refused_by_name() {
    let mut n = 0;
    for a in &TYPES {
        for b in &TYPES {
            if a.4 == 0 && b.4 == 0 {
                continue;
            }
            let (da, db) = (scale_den(a), scale_den(b));
            let want = match da.cmp(&db) {
                std::cmp::Ordering::Equal if b.1 <= a.1 && a.2 <= b.2 => Out::Ok,
                std::cmp::Ordering::Equal => Out::Code("R25001".to_owned()),
                // N14-L770: two decimal scales differing is Q25505 in both directions
                std::cmp::Ordering::Greater if a.4 > 0 && b.4 > 0 => Out::Code("Q25505".to_owned()),
                std::cmp::Ordering::Greater => Out::Code("R25009".to_owned()),
                std::cmp::Ordering::Less => Out::Code("Q25505".to_owned()),
            };
            let store = format!(
                "task blink(led: Pin[Output]) {{ static a: {} = {}; static on: bool = false; \
                 let r: {} = a; led.set(on); }}",
                a.0,
                init_of(a),
                b.0
            );
            assert_eq!(outcome(&store), want, "let r: {} = {}", b.0, a.0);
            n += 1;
        }
    }
    assert!(n >= 17 * 17 - 8 * 8, "the store table ran {n} cases");
}

// Card C3.10 (decisions N14-L489, N14-L490, N14-L499): `a *| b` is the exact product converted into
// the type of `a`, saturating; a product whose interval corners pass 63 bits is `Q25515`.

/// The conversion a `c = a *| b;` of states `a`, `b` (`ta`, `tb`) into `c` (`tc`) is read as.
fn sat_product(ta: &str, tb: &str, tc: &str) -> Expr {
    let items = ok(&format!(
        "task blink(led: Pin[Output]) {{ static a: {ta} = 0; static b: {tb} = 0; static c: {tc} = 0; \
         static on: bool = false; c = a *| b; led.set(on); }}"
    ));
    let Stmt::Assign { value, .. } = &items.tasks[0].body[0] else {
        panic!("assign first")
    };
    value.clone()
}

#[test]
fn a_saturating_product_is_the_exact_product_converted_with_sat() {
    // C3.10: i8 min times minus one is 128 exactly, which saturates to 127 in the type of `a`
    let Expr::Conv {
        value,
        from,
        to,
        range,
        ..
    } = sat_product("i8", "i8", "i8")
    else {
        panic!("a conversion")
    };
    assert_eq!(
        *value,
        Expr::Bin(
            BinOp::Mul,
            Box::new(Expr::State(0)),
            Box::new(Expr::State(1))
        )
    );
    assert_eq!((from.lo, from.hi, to.lo, to.hi), (-16256, 16384, -128, 127));
    assert_eq!(range, Some(RangeMode::Sat));
}

#[test]
fn a_negative_saturating_product_into_an_unsigned_left_operand_converts_into_it() {
    // the conversion is into `u8`, so a negative product clamps to 0 at run time (C3.10)
    let Expr::Conv {
        from, to, range, ..
    } = sat_product("u8", "i8", "u8")
    else {
        panic!("a conversion")
    };
    assert_eq!((from.lo, from.hi, to.lo, to.hi), (-32640, 32385, 0, 255));
    assert_eq!(range, Some(RangeMode::Sat));
}

#[test]
fn a_saturating_product_with_a_zero_factor_is_exact() {
    // `d *| 0`: the product interval is 0..=0, so the conversion never clamps
    let items = ok(
        "task blink(led: Pin[Output]) { static d: u8 = 200; static c: u8 = 0; static on: bool = false; \
         c = d *| 0; led.set(on); }",
    );
    let Stmt::Assign { value, .. } = &items.tasks[0].body[0] else {
        panic!("assign first")
    };
    let Expr::Conv { from, to, .. } = value else {
        panic!("a conversion, got {value:?}")
    };
    assert_eq!((from.lo, from.hi, to.hi), (0, 0, 255));
}

#[test]
fn a_saturating_product_past_63_bits_is_q25515() {
    let want = ["Q25515"];
    for body in [
        "static h: u32 = 0; static v: u32 = 0; v = h *| h;",
        "static h: u32 = 0; static v: u32 = 0; v *|= h;",
        "static h: u32 = 0; let p = h *| h;",
        "static h: u32 = 0; static v: i32 = 0; v = h *| h;",
    ] {
        let c = codes(with_task(&format!(
            "task blink(led: Pin[Output]) {{ static on: bool = false; {body} led.set(on); }}"
        )));
        assert_eq!(c, want, "{body}");
    }
    // a product inside 63 bits is not Q25515, and neither is the plain `*`
    for body in [
        "static h: u16 = 0; static v: u32 = 0; v = h *| h;",
        "static h: u32 = 0; let p = h * h;",
    ] {
        let got = with_task(&format!(
            "task blink(led: Pin[Output]) {{ static on: bool = false; {body} led.set(on); }}"
        ));
        assert!(
            !matches!(&got, Err(FrontFailure::User(ds)) if ds.iter().any(|d| d.code().to_string() == "Q25515")),
            "{body}: {got:?}"
        );
    }
}
