//! Runtime units of a band (lithos 4.3, 4.4; IC-BAND `unit`): magnitudes are held in the
//! coherent SI unit of the band's dimension; unequal dimensions in a sum, a difference,
//! `max`/`min`, a comparison expression or a narrowing are refused.

#![allow(clippy::many_single_char_names)]

use std::sync::OnceLock;

use regolith_num::{Exact, Interval};
use regolith_uncertain::{
    Band, BandError, BandExpr, ElemFn, NarrowBreach, Source, SourceBox, SourceId, drift, narrows_ok,
};
use regolith_units::{Dim, Unit, UnitTable};

fn table() -> &'static UnitTable {
    static T: OnceLock<UnitTable> = OnceLock::new();
    T.get_or_init(|| UnitTable::core().expect("core table"))
}

fn u(s: &str) -> Unit {
    table().parse_unit(s).expect("unit")
}

fn d(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

fn iv(lo: &str, hi: &str) -> Interval<Exact> {
    Interval::new(d(lo), d(hi)).unwrap()
}

fn boxed(x0: &str, name: &str, t: &str, unit: &str) -> Band<()> {
    Band::from_source(
        d(x0),
        &Source::design_box(SourceId::new("top", name), d(t)),
        &u(unit),
    )
}

fn wc_is(b: &Band<()>, lo: &str, hi: &str) {
    let w = b.wc();
    assert_eq!((w.lo(), w.hi()), (&d(lo), &d(hi)), "wc of {b:?}");
}

#[test]
fn a_band_carries_the_dimension_of_its_unit() {
    let v = boxed("3.3", "vref", "0.05", "V");
    assert_eq!(v.dim(), u("V").dim());
    let one: Band<()> = Band::exact(d("2"), &u("1"));
    assert!(one.dim().is_dimensionless());
}

#[test]
fn magnitudes_are_held_in_coherent_si() {
    let mv = boxed("3300", "vref", "50", "mV");
    wc_is(&mv, "3.25", "3.35");
    assert_eq!(mv.nominal(), d("3.3"));
    assert_eq!(mv.coefficient(&SourceId::new("top", "vref")), d("0.05"));
}

#[test]
fn equal_dimensions_of_different_scale_add() {
    let a = boxed("3300", "a", "0", "mV");
    let b = boxed("1", "b", "0.1", "V");
    let s = a.add(&b).expect("same dimension");
    wc_is(&s, "4.2", "4.4");
}

#[test]
fn unequal_dimensions_in_a_sum_are_kind_mismatch() {
    let v = boxed("1", "v", "0.1", "V");
    let i = boxed("1", "i", "0.1", "A");
    for e in [v.add(&i).unwrap_err(), v.sub(&i).unwrap_err()] {
        assert!(matches!(e, BandError::KindMismatch { .. }), "{e:?}");
        assert_eq!(e.code(), Some("R25301 kind_mismatch"));
        assert!(e.to_string().starts_with("R25301 kind_mismatch"), "{e}");
    }
    let e = v.max(&i).unwrap_err();
    assert_eq!(e.code(), Some("R25301 kind_mismatch"));
    let e = v.min(&i).unwrap_err();
    assert_eq!(e.code(), Some("R25301 kind_mismatch"));
}

#[test]
fn angle_only_difference_is_angle_exponent_mismatch() {
    let w = boxed("10", "w", "1", "rad/s");
    let f = boxed("10", "f", "1", "Hz");
    let e = w.add(&f).unwrap_err();
    assert!(
        matches!(e, BandError::AngleExponentMismatch { .. }),
        "{e:?}"
    );
    assert_eq!(e.code(), Some("R25314 angle_exponent_mismatch"));
}

#[test]
fn products_and_quotients_compose_dimensions() {
    let v = boxed("2", "v", "0", "V");
    let i = boxed("3", "i", "0", "A");
    let p: Band<()> = v.mul(&i).unwrap();
    assert_eq!(p.dim(), u("W").dim());
    wc_is(&p, "6", "6");
    let r: Band<()> = v.div(&i).unwrap();
    assert_eq!(r.dim(), u("ohm").dim());
    // the product is comparable with a watt band, the quotient is not
    let w = boxed("1", "w", "0", "W");
    assert!(p.add(&w).is_ok());
    assert_eq!(r.add(&w).unwrap_err().code(), Some("R25301 kind_mismatch"));
}

#[test]
fn powers_compose_dimensions() {
    let a = boxed("4", "a", "0", "m^2");
    let s: Band<()> = a.apply(ElemFn::Sqrt).unwrap();
    assert_eq!(s.dim(), u("m").dim());
    let r: Band<()> = a.apply(ElemFn::Recip).unwrap();
    assert_eq!(r.dim(), u("1/m^2").dim());
    let p: Band<()> = a.apply(ElemFn::Pow(-2)).unwrap();
    assert_eq!(p.dim(), u("m^-4").dim());
    let k: Band<()> = a.apply(ElemFn::Abs).unwrap();
    assert_eq!(k.dim(), a.dim());
}

#[test]
fn transcendental_operands_with_a_dimension_are_refused() {
    let v = boxed("1", "v", "0.1", "V");
    for f in [ElemFn::Exp, ElemFn::Ln, ElemFn::Sin, ElemFn::Cos] {
        let e = v.apply::<()>(f).unwrap_err();
        assert_eq!(e.code(), Some("R25301 kind_mismatch"), "{f:?}: {e:?}");
    }
}

#[test]
fn a_dimensionless_operand_gives_a_dimensionless_exp() {
    let x = boxed("1", "x", "0.1", "1");
    let y: Band<()> = x.apply(ElemFn::Exp).unwrap();
    assert!(y.dim().is_dimensionless());
}

#[test]
fn sin_and_cos_take_an_angle() {
    let a = boxed("1", "a", "0.1", "rad");
    let s: Band<()> = a.apply(ElemFn::Sin).unwrap();
    assert!(s.dim().is_dimensionless());
    let deg = boxed("90", "b", "0", "deg");
    assert!(deg.apply::<()>(ElemFn::Cos).is_ok());
}

#[test]
fn absolute_temperature_converts_with_its_offset() {
    let t: Band<()> = Band::exact(d("25"), &u("degC"));
    wc_is(&t, "298.15", "298.15");
    assert_eq!(t.dim(), u("K").dim());
}

#[test]
fn expression_evaluation_refuses_a_mixed_sum() {
    let v = boxed("1", "v", "0.1", "V");
    let i = boxed("1", "i", "0.1", "A");
    let e = BandExpr::add(BandExpr::leaf(v), BandExpr::leaf(i))
        .eval()
        .unwrap_err();
    assert_eq!(e.code(), Some("R25301 kind_mismatch"));
}

#[test]
fn narrowing_across_dimensions_is_refused() {
    let new = boxed("1", "a", "0.1", "V");
    let old = boxed("1", "a", "0.2", "A");
    let z = iv("0", "0");
    let e = narrows_ok(&new, &old, &z, &z, &SourceBox::new(Vec::new())).unwrap_err();
    assert!(matches!(e, NarrowBreach::KindMismatch { .. }), "{e:?}");
    assert_eq!(e.code(), "R25301 kind_mismatch");
}

#[test]
fn drift_takes_the_unit_of_its_rate() {
    let b: Band<()> = drift(iv("0", "10"), &iv("0", "1"), &u("mV"));
    wc_is(&b, "0", "0.01");
    assert_eq!(b.dim(), u("V").dim());
}

#[test]
fn dim_of_a_derived_band_matches_units_dim_arithmetic() {
    let v = u("V").dim();
    let a = u("A").dim();
    let w: Dim = v.mul(&a).unwrap();
    assert_eq!(w, u("W").dim());
}

#[test]
fn dimension_refusals_have_codes() {
    let v = boxed("1", "v", "0.1", "V");
    let i = boxed("1", "i", "0.1", "A");
    let e = v.add(&i).unwrap_err();
    assert_eq!(BandError::code(&e), Some("R25301 kind_mismatch"));
    let z = iv("0", "0");
    let n = narrows_ok(&v, &i, &z, &z, &SourceBox::new(Vec::new())).unwrap_err();
    assert_eq!(NarrowBreach::code(&n), "R25301 kind_mismatch");
}
