//! The engine's one correctness property (lithos 4.4 Propagation, 4.10 IC-BAND): for every
//! expression and every vertex of its source box, and for sampled interior points, the value of
//! the expression at the point lies inside `band.wc()`.
//!
//! The spec pins a 4096-point Philox sample from the case file; `regolith-rng` is not
//! implemented yet, so interior points come from proptest here (a stand-in, not the pinned sample).

#![allow(clippy::many_single_char_names, clippy::similar_names)]

use proptest::prelude::*;
use regolith_num::Exact;
use regolith_uncertain::{Band, BandExpr, ElemFn, Source, SourceId};

const NAMES: [&str; 3] = ["a", "b", "c"];

#[derive(Clone, Debug)]
enum E {
    Src(usize, i64, i64),
    Const(i64),
    Add(Box<E>, Box<E>),
    Sub(Box<E>, Box<E>),
    Mul(Box<E>, Box<E>),
    Div(Box<E>, Box<E>),
    Scale(Box<E>, i64),
    Max(Box<E>, Box<E>),
    Min(Box<E>, Box<E>),
    F(Box<E>, u8),
}

fn q(n: i64, d: i64) -> Exact {
    Exact::ratio(n, d).unwrap()
}

fn id(i: usize) -> SourceId {
    SourceId::new("t", NAMES[i])
}

fn func(k: u8) -> ElemFn {
    match k % 9 {
        0 => ElemFn::Recip,
        1 => ElemFn::Sqrt,
        2 => ElemFn::Exp,
        3 => ElemFn::Ln,
        4 => ElemFn::Abs,
        5 => ElemFn::Sin,
        6 => ElemFn::Cos,
        7 => ElemFn::Pow(2),
        _ => ElemFn::Pow(-1),
    }
}

fn leaf() -> impl Strategy<Value = E> {
    prop_oneof![
        (0usize..3, -20i64..=20, 0i64..=10).prop_map(|(i, x, t)| E::Src(i, x, t)),
        (-20i64..=20).prop_map(E::Const),
    ]
}

fn expr() -> impl Strategy<Value = E> {
    leaf().prop_recursive(3, 16, 2, |inner| {
        prop_oneof![
            (inner.clone(), inner.clone()).prop_map(|(a, b)| E::Add(Box::new(a), Box::new(b))),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| E::Sub(Box::new(a), Box::new(b))),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| E::Mul(Box::new(a), Box::new(b))),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| E::Div(Box::new(a), Box::new(b))),
            (inner.clone(), -5i64..=5).prop_map(|(a, k)| E::Scale(Box::new(a), k)),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| E::Max(Box::new(a), Box::new(b))),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| E::Min(Box::new(a), Box::new(b))),
            (inner, any::<u8>()).prop_map(|(a, k)| E::F(Box::new(a), k)),
        ]
    })
}

/// Leaves are `x/4 + (t/10) e_i`; the same source index gives one shared source.
fn build(e: &E) -> BandExpr {
    match e {
        E::Src(i, x, t) => {
            let s = Source::design_box(id(*i), q(*t, 10));
            BandExpr::leaf(Band::from_source(q(*x, 4), &s, one()))
        }
        E::Const(x) => BandExpr::leaf(Band::exact(q(*x, 4), one())),
        E::Add(a, b) => BandExpr::add(build(a), build(b)),
        E::Sub(a, b) => BandExpr::sub(build(a), build(b)),
        E::Mul(a, b) => BandExpr::mul(build(a), build(b)),
        E::Div(a, b) => BandExpr::div(build(a), build(b)),
        E::Scale(a, k) => BandExpr::scale(build(a), q(*k, 3)),
        E::Max(a, b) => BandExpr::max(build(a), build(b)),
        E::Min(a, b) => BandExpr::min(build(a), build(b)),
        E::F(a, k) => BandExpr::apply(build(a), func(*k)),
    }
}

/// An independent exact evaluator for the rational subset; `None` past it (or on a pole).
fn exact_at(e: &E, p: &[Exact; 3]) -> Option<Exact> {
    Some(match e {
        E::Src(i, x, t) => q(*x, 4)
            .checked_add(&q(*t, 10).checked_mul(&p[*i]).ok()?)
            .ok()?,
        E::Const(x) => q(*x, 4),
        E::Add(a, b) => exact_at(a, p)?.checked_add(&exact_at(b, p)?).ok()?,
        E::Sub(a, b) => exact_at(a, p)?.checked_sub(&exact_at(b, p)?).ok()?,
        E::Mul(a, b) => exact_at(a, p)?.checked_mul(&exact_at(b, p)?).ok()?,
        E::Div(a, b) => exact_at(a, p)?.checked_div(&exact_at(b, p)?).ok()?,
        E::Scale(a, k) => exact_at(a, p)?.checked_mul(&q(*k, 3)).ok()?,
        E::Max(a, b) => exact_at(a, p)?.max(exact_at(b, p)?),
        E::Min(a, b) => exact_at(a, p)?.min(exact_at(b, p)?),
        E::F(a, k) => {
            let x = exact_at(a, p)?;
            match func(*k) {
                ElemFn::Abs => {
                    if x.signum() < 0 {
                        -x
                    } else {
                        x
                    }
                }
                ElemFn::Pow(2) => x.checked_mul(&x).ok()?,
                ElemFn::Recip | ElemFn::Pow(-1) => Exact::one().checked_div(&x).ok()?,
                _ => return None,
            }
        }
    })
}

fn check(e: &E, points: &[[Exact; 3]]) -> Result<(), TestCaseError> {
    let x = build(e);
    let Ok(band) = x.eval() else {
        // R25414 operand_outside_domain (or not inline): nothing to contain.
        return Ok(());
    };
    let w = band.wc();
    for p in points {
        let pt: Vec<(SourceId, Exact)> = (0..3).map(|i| (id(i), p[i].clone())).collect();
        if let Some(v) = exact_at(e, p) {
            prop_assert!(w.contains(&v), "{e:?} at {p:?}: {v:?} outside {w:?}");
        }
        let at = x.eval_at(&pt);
        prop_assert!(
            at.is_ok(),
            "{e:?}: point evaluation refused at {p:?}: {at:?}"
        );
        let v = at.unwrap().wc();
        prop_assert!(
            v.lo() <= w.hi() && v.hi() >= w.lo(),
            "{e:?} at {p:?}: point enclosure {v:?} misses {w:?}"
        );
    }
    Ok(())
}

fn vertices() -> Vec<[Exact; 3]> {
    let mut out = Vec::new();
    for m in 0..8 {
        let s = |b: i32| {
            if m & (1 << b) == 0 {
                -Exact::one()
            } else {
                Exact::one()
            }
        };
        out.push([s(0), s(1), s(2)]);
    }
    out
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    #[test]
    fn wc_contains_every_vertex_and_sampled_point(
        e in expr(),
        samples in prop::collection::vec((-1000i64..=1000, -1000i64..=1000, -1000i64..=1000), 0..4),
    ) {
        let mut pts = vertices();
        pts.push([Exact::zero(), Exact::zero(), Exact::zero()]);
        for (a, b, c) in samples {
            pts.push([q(a, 1000), q(b, 1000), q(c, 1000)]);
        }
        check(&e, &pts)?;
    }
}

#[test]
fn shared_source_ratio_cancels() {
    // a ratiometric reading: (v * k) / v has the v source cancel to first order
    let v = BandExpr::leaf(Band::from_source(
        q(33, 10),
        &Source::design_box(id(0), q(1, 10)),
        one(),
    ));
    let r = BandExpr::div(BandExpr::scale(v.clone(), q(1, 2)), v)
        .eval()
        .unwrap();
    let w = r.wc();
    assert!(w.contains(&q(1, 2)));
    // without identity the width would be about 2 * 0.05 / 3.3 * 2 = 0.06
    assert!(w.hi().checked_sub(w.lo()).unwrap() < q(1, 100), "{w:?}");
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
