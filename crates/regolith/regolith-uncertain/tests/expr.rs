//! `BandExpr` forms built and evaluated directly (lithos 4.4, 4.10 IC-BAND): `sub`, `apply`, `max`
//! and `min`, each equal to the `Band` operation it names (ticket ~JND80H7, COV001).

use regolith_num::Exact;
use regolith_uncertain::{Band, BandExpr, ElemFn, Source, SourceId};

fn d(s: &str) -> Exact {
    Exact::from_decimal(s).expect("decimal")
}

fn one() -> &'static regolith_units::Unit {
    static ONE: std::sync::OnceLock<regolith_units::Unit> = std::sync::OnceLock::new();
    ONE.get_or_init(|| {
        regolith_units::UnitTable::core()
            .expect("core table")
            .parse_unit("1")
            .expect("unit 1")
    })
}

fn boxed(x0: &str, name: &str, t: &str) -> BandExpr {
    let s = Source::design_box(SourceId::new("top", name), d(t));
    BandExpr::leaf(Band::from_source(d(x0), &s, one()))
}

fn wc(e: &BandExpr) -> (Exact, Exact) {
    let w = e.eval().expect("evaluates").wc();
    (w.lo().clone(), w.hi().clone())
}

#[test]
fn sub_of_independent_sources_adds_radii_and_of_one_source_cancels() {
    let e = BandExpr::sub(boxed("5", "a", "1"), boxed("1", "b", "1"));
    assert_eq!(wc(&e), (d("2"), d("6")));
    let x = boxed("5", "a", "1");
    assert_eq!(wc(&BandExpr::sub(x.clone(), x)), (d("0"), d("0")));
}

#[test]
fn apply_evaluates_the_elementary_function() {
    let e = BandExpr::apply(BandExpr::leaf(Band::exact(d("2.25"), one())), ElemFn::Sqrt);
    assert_eq!(wc(&e), (d("1.5"), d("1.5")));
    let z = BandExpr::apply(BandExpr::leaf(Band::exact(d("0"), one())), ElemFn::Exp);
    assert_eq!(wc(&z), (d("1"), d("1")));
}

#[test]
fn max_and_min_without_a_kink_take_one_branch() {
    let (x, y) = (boxed("5", "a", "1"), boxed("1", "b", "1"));
    assert_eq!(wc(&BandExpr::max(x.clone(), y.clone())), (d("4"), d("6")));
    assert_eq!(wc(&BandExpr::min(x, y)), (d("0"), d("2")));
}
