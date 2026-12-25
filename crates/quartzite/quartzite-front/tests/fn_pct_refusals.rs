//! `.wrap` on or from a decimal scale, and `.trunc` of a possibly negative source into a decimal
//! scale, in a `fn` body: `Q25517 pct_form_not_built` (N14-L642, s08 8.1.1). A non-negative
//! `.trunc` is exact (it is `.floor`) and stays accepted; binary-only `.wrap` is unchanged.

use quartzite_front::items::fnbody::{FnRun, Opts, analyze};

fn one(body: &str, params: &str, ret: &str) -> FnRun {
    let src = format!("fn f({params}) -> {ret} {{ {body} }}");
    analyze(&src, &Opts::default())
        .into_iter()
        .find(|r| r.name == "f")
        .expect("fn f")
}

fn codes(r: &FnRun) -> Vec<&'static str> {
    r.diags.iter().map(|d| d.code).collect()
}

#[test]
fn wrap_a_wider_pct_into_a_pct_is_q25517() {
    let r = one("return x.to(pct<u8>, .wrap);", "x: pct<u16>", "pct<u8>");
    assert_eq!(codes(&r), ["Q25517"], "{:?}", r.not_built);
}

#[test]
fn wrap_a_binary_integer_into_a_pct_is_q25517() {
    let r = one("return x.to(pct<u16>, .wrap);", "x: u8", "pct<u16>");
    assert_eq!(codes(&r), ["Q25517"]);
}

#[test]
fn wrap_a_pct_into_a_binary_fixed_is_q25517() {
    let r = one(
        "return x.to(fixed<u8, frac: 0>, .wrap);",
        "x: pct<u16>",
        "fixed<u8, frac: 0>",
    );
    assert_eq!(codes(&r), ["Q25517"]);
}

#[test]
fn wrap_a_pct_into_the_same_pct_is_q25517() {
    // the same width, same scale: still a wrap on a decimal scale
    let r = one("return x.to(pct<u16>, .wrap);", "x: pct<u16>", "pct<u16>");
    assert_eq!(codes(&r), ["Q25517"]);
}

#[test]
fn wrap_with_a_rounding_word_is_still_q25517() {
    let r = one(
        "return x.to(pct<u8>, .round, .wrap);",
        "x: pct<u16>",
        "pct<u8>",
    );
    assert_eq!(codes(&r), ["Q25517"]);
}

#[test]
fn trunc_of_a_possibly_negative_source_into_pct_is_q25517() {
    let r = one(
        "return x.to(pct<u16>, .trunc, .sat);",
        "x: fixed<int<-1..=8192>, frac: 13>",
        "pct<u16>",
    );
    assert_eq!(codes(&r), ["Q25517"], "{:?}", r.not_built);
}

#[test]
fn trunc_of_a_non_negative_source_is_exact_like_floor() {
    let src = |w: &str| {
        one(
            &format!("return x.to(pct<u16>, .{w});"),
            "x: fixed<int<0..=8192>, frac: 13>",
            "pct<u16>",
        )
    };
    let (t, f) = (src("trunc"), src("floor"));
    assert!(t.diags.is_empty(), "{:?}", t.diags);
    assert!(f.diags.is_empty(), "{:?}", f.diags);
    let (t, f) = (t.summary.expect("typed"), f.summary.expect("typed"));
    assert_eq!(
        t.fields.iter().map(|x| (x.lo, x.hi)).collect::<Vec<_>>(),
        f.fields.iter().map(|x| (x.lo, x.hi)).collect::<Vec<_>>()
    );
}

#[test]
fn binary_trunc_of_a_negative_source_is_unchanged() {
    let r = one(
        "return x.to(fixed<i16, frac: 0>, .trunc);",
        "x: fixed<i16, frac: 3>",
        "fixed<i16, frac: 0>",
    );
    assert!(r.diags.is_empty(), "{:?} {:?}", r.diags, r.not_built);
}

#[test]
fn binary_wrap_is_not_a_decimal_refusal() {
    let r = one(
        "return x.to(fixed<u8, frac: 0>, .wrap);",
        "x: fixed<u16, frac: 0>",
        "fixed<u8, frac: 0>",
    );
    assert!(!codes(&r).contains(&"Q25517"), "{:?}", r.diags);
}

// N14-L770: a store never changes a scale; the S4 into S2 store is Q25505, not R25009.
#[test]
fn a_result_store_of_pct_u16_into_pct_u8_is_q25505() {
    let r = one("return x;", "x: pct<u16>", "pct<u8>");
    assert_eq!(codes(&r), ["Q25505"], "{:?}", r.diags);
}

#[test]
fn a_result_store_of_pct_u8_into_pct_u16_is_q25505() {
    let r = one("return x;", "x: pct<u8>", "pct<u16>");
    assert_eq!(codes(&r), ["Q25505"], "{:?}", r.diags);
}

#[test]
fn an_annotated_let_of_pct_u16_into_pct_u8_is_q25505() {
    let r = one("let y: pct<u8> = x; return y;", "x: pct<u16>", "pct<u8>");
    assert_eq!(codes(&r), ["Q25505"], "{:?}", r.diags);
}

#[test]
fn trap_and_check_on_a_pct_are_q25517() {
    for w in [".trap", ".check"] {
        let r = one(
            &format!("return x.to(pct<u8>, .round, {w});"),
            "x: pct<u16>",
            "pct<u8>",
        );
        assert_eq!(codes(&r), ["Q25517"], "{w}: {:?}", r.diags);
    }
}

#[test]
fn pct_u8_to_pct_u16_widens_exactly_and_to_duty_needs_a_range_word() {
    let ok = one("return x.to(pct<u16>);", "x: pct<u8>", "pct<u16>");
    assert!(ok.diags.is_empty(), "{:?}", ok.diags);
    let bad = one("return x.to(Duty);", "x: pct<u8>", "Duty");
    assert_eq!(codes(&bad), ["R25001"], "{:?}", bad.diags);
    let sat = one("return x.to(Duty, .sat);", "x: pct<u8>", "Duty");
    assert!(sat.diags.is_empty(), "{:?}", sat.diags);
}
