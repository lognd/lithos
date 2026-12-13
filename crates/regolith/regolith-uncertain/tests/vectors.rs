//! Kernel vectors of record (`docs/spec/lithos/04_regolith/vectors`; corpus copies under `conformance/lithos`).

#![allow(clippy::many_single_char_names, clippy::similar_names)]

use std::path::PathBuf;

use regolith_num::{Exact, Interval};
use regolith_uncertain::{
    Band, BandExpr, CmpOp, ElemFn, Source, SourceId, Verdict, compare, compare_within,
};
use serde_json::Value;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn load(rel: &str) -> Value {
    let text = std::fs::read_to_string(root().join(rel)).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// A number of a vector: CN (`p/q`), a decimal, or `0x<hex>*2^<e>`.
fn num(v: &Value) -> Exact {
    let s = v.as_str().unwrap();
    if let Some(rest) = s.strip_prefix("0x") {
        let (hex, e) = rest.split_once("*2^").unwrap();
        let mut m = Exact::zero();
        for c in hex.chars() {
            let dgt = i64::from(c.to_digit(16).unwrap());
            m = m
                .checked_mul(&Exact::from_int(16))
                .unwrap()
                .checked_add(&Exact::from_int(dgt))
                .unwrap();
        }
        let e: i32 = e.parse().unwrap();
        let p = Exact::from_int(2).checked_pow_ratio(e.abs(), 1).unwrap();
        return if e < 0 {
            m.checked_div(&p).unwrap()
        } else {
            m.checked_mul(&p).unwrap()
        };
    }
    if let Some((p, q)) = s.split_once('/') {
        let (p, q) = (
            Exact::from_decimal(p).unwrap(),
            Exact::from_decimal(q).unwrap(),
        );
        return p.checked_div(&q).unwrap();
    }
    Exact::from_decimal(s).unwrap()
}

fn wc_parts(s: &str) -> (Exact, Exact) {
    let (lo, hi) = s.split_once("..=").unwrap();
    (num(&Value::from(lo)), num(&Value::from(hi)))
}

#[test]
fn compare_vector_01() {
    let v = load("conformance/lithos/compare/vector_01.json");
    let mut n = 0;
    for case in v["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut b: Band<()> = Band::exact(num(&case["x0"]), one());
        for (i, c) in case["design_box"].as_array().unwrap().iter().enumerate() {
            let s = Source::design_box(SourceId::new("v", &format!("b{i}")), Exact::one());
            b = b
                .add(&Band::from_source(Exact::zero(), &s, one()).scale(&num(c)))
                .unwrap();
        }
        for (i, c) in case["design_disc"].as_array().unwrap().iter().enumerate() {
            let s = Source::design_disc(SourceId::new("v", &format!("d{i}")), Exact::one());
            let c = c.as_array().unwrap();
            b = b
                .add(&Band::from_disc(
                    Exact::zero(),
                    &s,
                    &num(&c[0]),
                    &num(&c[1]),
                    one(),
                ))
                .unwrap();
        }
        for c in case["enclosure"].as_array().unwrap() {
            let r = num(c);
            let e = Band::enclosure(&Interval::new(-r.clone(), r).unwrap(), one());
            b = b.add(&e).unwrap();
        }
        let (lo, hi) = wc_parts(case["wc"].as_str().unwrap());
        let w = b.wc();
        assert_eq!((w.lo(), w.hi()), (&lo, &hi), "{name}: wc");
        let x = BandExpr::leaf(b);
        let verdict = match case["op"].as_str().unwrap() {
            "within" => {
                let l = case["limit"].as_array().unwrap();
                compare_within(&x, &Interval::new(num(&l[0]), num(&l[1])).unwrap()).unwrap()
            }
            op => {
                let op = match op {
                    "<=" => CmpOp::Le,
                    "<" => CmpOp::Lt,
                    ">=" => CmpOp::Ge,
                    ">" => CmpOp::Gt,
                    o => panic!("op {o}"),
                };
                compare(&x, op, &num(&case["limit"])).unwrap()
            }
        };
        let outcome = case["outcome"].as_str().unwrap();
        match (&verdict, outcome) {
            (Verdict::Proved, "proved") | (Verdict::Unproved(_), "unproved") => {}
            (Verdict::Refuted { value, .. }, "refuted") => {
                assert_eq!(value, &num(&case["witness_value"]), "{name}: witness");
            }
            _ => panic!("{name}: got {verdict:?}, want {outcome}"),
        }
        n += 1;
    }
    assert_eq!(n, 17);
}

#[test]
fn debt_vector_01_swings_are_twice_the_coefficient() {
    let v = load("conformance/lithos/debt/vector_01.json");
    for case in v["cases"].as_array().unwrap() {
        let Some(swings) = case["swings"].as_array() else {
            continue;
        };
        for (i, (t, sw)) in case["terms_d_w_class"]
            .as_array()
            .unwrap()
            .iter()
            .zip(swings)
            .enumerate()
        {
            let t = t.as_array().unwrap();
            let (dk, w) = (num(&t[0]), num(&t[1]));
            let id = SourceId::new("term", &format!("{i}"));
            let half = w.checked_div(&Exact::from_int(2)).unwrap();
            let term: Band<()> =
                Band::from_source(Exact::zero(), &Source::design_box(id.clone(), half), one());
            let slack = term.scale(&dk);
            let a = slack.coefficient(&id);
            let a = if a.signum() < 0 { -a } else { a };
            assert_eq!(a.checked_mul(&Exact::from_int(2)).unwrap(), num(sw));
        }
    }
}

#[test]
fn elementary_vector_01_enclosures_hold_the_true_value() {
    let v = load("conformance/lithos/numeric/elementary_vector_01.json");
    let cases = &v["cases"];
    let check = |key: &str, b: Band<()>| {
        let (lo, hi) = (num(&cases[key]["lo"]), num(&cases[key]["hi"]));
        let w = b.wc();
        assert!(w.lo() <= &hi && w.hi() >= &lo, "{key}: {w:?}");
        // and tight: within 2^-80 of the vector pair
        let tol = Exact::from_int(1)
            .checked_div(&Exact::from_int(2).checked_pow_ratio(80, 1).unwrap())
            .unwrap();
        assert!(w.hi().checked_sub(w.lo()).unwrap() <= tol, "{key}: loose");
    };
    check(
        "sqrt(5)",
        Band::<()>::exact(Exact::from_int(5), one())
            .apply(ElemFn::Sqrt)
            .unwrap(),
    );
    check(
        "sqrt(3)",
        Band::<()>::exact(Exact::from_int(3), one())
            .apply(ElemFn::Sqrt)
            .unwrap(),
    );
    check(
        "exp(1)",
        Band::<()>::exact(Exact::one(), one())
            .apply(ElemFn::Exp)
            .unwrap(),
    );
    check(
        "ln(100)",
        Band::<()>::exact(Exact::from_int(100), one())
            .apply(ElemFn::Ln)
            .unwrap(),
    );
    let q = Band::<()>::exact(Exact::ratio(9, 4).unwrap(), one())
        .apply::<()>(ElemFn::Sqrt)
        .unwrap();
    assert_eq!(q.wc().lo(), &num(&cases["sqrt(9/4)"]["lo"]));
}

#[test]
fn affine_vector_01_mul_identity() {
    // The mul row gives only the result; its wc is x0 +/- (e1 + e2 + r).
    let v = load("conformance/lithos/numeric/affine_vector_01.json");
    let m = &v["mul"];
    let rad = num(&m["e1"])
        .checked_add(&num(&m["e2"]))
        .unwrap()
        .checked_add(&num(&m["r"]))
        .unwrap();
    let x0 = num(&m["x0"]);
    let (lo, hi) = wc_parts(m["wc"].as_str().unwrap());
    assert_eq!(x0.checked_sub(&rad).unwrap(), lo);
    assert_eq!(x0.checked_add(&rad).unwrap(), hi);
}

/// The dimensionless unit `1`.
fn one() -> &'static regolith_units::Unit {
    static ONE: std::sync::OnceLock<regolith_units::Unit> = std::sync::OnceLock::new();
    ONE.get_or_init(|| {
        regolith_units::UnitTable::core()
            .expect("core table")
            .parse_unit("1")
            .expect("unit 1")
    })
}
