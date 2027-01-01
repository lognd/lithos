//! IC-BAND behaviour (lithos 4.4, 4.7 Affine forms, 4.10 IC-BAND).

#![allow(clippy::many_single_char_names, clippy::similar_names)]

use regolith_num::{Exact, Interval};
use regolith_uncertain::{
    Band, BandError, BandExpr, CmpOp, Dist, ElemFn, NarrowBreach, Source, SourceBox, SourceId,
    SourceTable, Verdict, compare, compare_within, correlate, drift, narrows_ok,
};

fn d(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

fn iv(lo: &str, hi: &str) -> Interval<Exact> {
    Interval::new(d(lo), d(hi)).unwrap()
}

fn id(s: &str) -> SourceId {
    SourceId::new("top", s)
}

fn boxed(x0: &str, name: &str, t: &str) -> Band<()> {
    Band::from_source(d(x0), &Source::design_box(id(name), d(t)), one())
}

fn wc_is(b: &Band<()>, lo: &str, hi: &str) {
    let w = b.wc();
    assert_eq!((w.lo(), w.hi()), (&d(lo), &d(hi)), "wc of {b:?}");
}

#[test]
fn exact_band_is_a_point() {
    let b: Band<()> = Band::exact(d("3.3"), one());
    wc_is(&b, "3.3", "3.3");
    assert_eq!(b.nominal(), d("3.3"));
    assert!(!b.is_conservative());
}

#[test]
fn shared_source_cancels_exactly() {
    let v = boxed("3.3", "vref", "0.05");
    wc_is(&v, "3.25", "3.35");
    let z = v.sub(&v).unwrap();
    wc_is(&z, "0", "0");
    let two = v.add(&v).unwrap();
    wc_is(&two, "6.5", "6.7");
    assert!(!z.is_conservative());
}

#[test]
fn independent_sources_add_radii() {
    let a = boxed("1", "a", "0.1");
    let b = boxed("2", "b", "0.2");
    wc_is(&a.add(&b).unwrap(), "2.7", "3.3");
    wc_is(&a.sub(&b).unwrap(), "-1.3", "-0.7");
}

#[test]
fn asymmetric_tol_shifts_nominal() {
    let s = Source::design_box(id("r"), d("0"));
    let b: Band<()> = Band::tol(&d("10"), &s, &d("1"), &d("3"), one());
    wc_is(&b, "9", "13");
    assert_eq!(b.nominal(), d("11"));
    assert_eq!(b.coefficient(&id("r")), d("2"));
}

#[test]
fn scale_and_neg() {
    let a = boxed("1", "a", "0.1");
    wc_is(&a.scale(&d("-2")), "-2.2", "-1.8");
    wc_is(&a.neg(), "-1.1", "-0.9");
}

#[test]
fn enclosure_interval_is_fresh_and_never_cancels() {
    let e: Band<()> = Band::enclosure(&iv("1", "3"), one());
    wc_is(&e, "1", "3");
    wc_is(&e.sub(&e).unwrap(), "-2", "2");
}

#[test]
fn mul_affine_form() {
    // x = 2 + 0.1 e1, y = 3 + 0.2 e2 + 0.05 fresh
    let x = boxed("2", "e1", "0.1");
    let y = boxed("3", "e2", "0.2")
        .add(&Band::enclosure(&iv("-0.05", "0.05"), one()))
        .unwrap();
    let z: Band<()> = x.mul(&y).unwrap();
    assert_eq!(z.nominal(), d("6"));
    assert_eq!(z.coefficient(&id("e1")), d("0.3"));
    assert_eq!(z.coefficient(&id("e2")), d("0.4"));
    // rz = |2|*0.05 + |3|*0 + 0.1 * 0.25
    assert_eq!(z.remainder(), d("0.125"));
    wc_is(&z, "5.175", "6.825");
    assert!(z.is_conservative());
}

#[test]
fn sqrt_min_range_form_matches_vector() {
    // affine_vector_01: sqrt of 4 +/- 1
    let x = boxed("4", "e1", "1");
    let z: Band<()> = x.apply(ElemFn::Sqrt).unwrap();
    let alpha = z.coefficient(&id("e1"));
    // 0xe4f92e2dff6ec9ab * 2^-66
    let m = Exact::from_decimal("16499269484942379435").unwrap();
    let p = Exact::from_int(2).checked_pow_ratio(66, 1).unwrap();
    assert_eq!(alpha, m.checked_div(&p).unwrap());
    let w = z.wc();
    assert!(w.lo() <= &d("1.7320508075688773") && w.hi() >= &d("2.236067977499789696"));
    let near = |v: &Exact, t: &str| {
        let diff = v.checked_sub(&d(t)).unwrap();
        diff <= d("0.000000000001") && diff >= d("-0.000000000001")
    };
    assert!(near(&z.nominal(), "1.9840593925343335"));
    assert!(near(&z.remainder(), "0.02840178721547723"));
    assert!(z.is_conservative());
}

#[test]
fn sqrt_of_a_square_is_exact() {
    let b: Band<()> = Band::exact(d("2.25"), one());
    let s: Band<()> = b.apply(ElemFn::Sqrt).unwrap();
    wc_is(&s, "1.5", "1.5");
}

#[test]
fn sqrt_of_five_brackets_the_root() {
    let five: Band<()> = Band::<()>::exact(d("5"), one())
        .apply(ElemFn::Sqrt)
        .unwrap();
    let w = five.wc();
    assert!(w.lo() < w.hi());
    assert!(w.lo() <= &d("2.23606797749978969641") && w.hi() >= &d("2.23606797749978969640"));
}

#[test]
fn exp_of_one_brackets_e() {
    let e: Band<()> = Band::<()>::exact(d("1"), one()).apply(ElemFn::Exp).unwrap();
    assert!(
        e.wc().lo() <= &d("2.71828182845904523536028748")
            && e.wc().hi() >= &d("2.71828182845904523536028747")
    );
}

#[test]
fn ln_of_100_brackets_the_value() {
    let l: Band<()> = Band::<()>::exact(d("100"), one())
        .apply(ElemFn::Ln)
        .unwrap();
    let w = l.wc();
    assert!(w.lo() <= &d("4.6051701859880913681") && w.hi() >= &d("4.6051701859880913680"));
}

#[test]
fn exp_of_zero_is_one() {
    let z: Band<()> = Band::<()>::exact(d("0"), one()).apply(ElemFn::Exp).unwrap();
    wc_is(&z, "1", "1");
}

#[test]
fn partial_operation_outside_domain_is_refused() {
    let x = boxed("0", "e1", "1");
    let r: Result<Band<()>, _> = x.apply(ElemFn::Recip);
    assert!(matches!(r, Err(BandError::OperandOutsideDomain { .. })));
    assert_eq!(r.unwrap_err().code(), Some("R25414 operand_outside_domain"));
    assert!(x.apply::<()>(ElemFn::Sqrt).is_err());
    assert!(x.apply::<()>(ElemFn::Ln).is_err());
    let y = boxed("1", "e2", "0.5");
    assert!(y.div::<(), ()>(&x).is_err());
    assert!(x.div::<(), ()>(&y).is_ok());
}

#[test]
fn atan_is_not_inline() {
    let x = boxed("1", "e1", "0.5");
    assert!(matches!(
        x.apply::<()>(ElemFn::Atan),
        Err(BandError::NotInline { .. })
    ));
}

#[test]
fn abs_kink_inside_range_is_hull_and_recorded() {
    let x = boxed("0.5", "e1", "1");
    let a: Band<()> = x.apply(ElemFn::Abs).unwrap();
    wc_is(&a, "0", "1.5");
    assert_eq!(a.kinks().len(), 1);
    assert_eq!(a.kinks()[0].sources, vec![id("e1")]);
    assert!(a.is_conservative());
}

#[test]
fn abs_away_from_the_kink_is_exact() {
    let y = boxed("2", "e1", "1");
    let b: Band<()> = y.apply(ElemFn::Abs).unwrap();
    wc_is(&b, "1", "3");
    assert!(b.kinks().is_empty());
    let n: Band<()> = y.neg().apply(ElemFn::Abs).unwrap();
    wc_is(&n, "1", "3");
    assert_eq!(n.coefficient(&id("e1")), d("1"));
}

#[test]
fn max_min_without_kink_are_exact_branch() {
    let x = boxed("5", "a", "1");
    let y = boxed("1", "b", "1");
    let m = x.max(&y).unwrap();
    assert_eq!(m.coefficient(&id("a")), d("1"));
    assert_eq!(m.coefficient(&id("b")), d("0"));
    wc_is(&m, "4", "6");
    let n = x.min(&y).unwrap();
    wc_is(&n, "0", "2");
    let s = x.saturate(&d("0"), &d("4.5"));
    assert!(s.wc().lo() <= &d("4") && s.wc().hi() >= &d("4.5"));
    assert_eq!(s.kinks().len(), 1);
}

#[test]
fn pow_is_fold_of_mul() {
    let x = boxed("2", "a", "0.1");
    let p: Band<()> = x.apply(ElemFn::Pow(2)).unwrap();
    let m: Band<()> = x.mul(&x).unwrap();
    assert_eq!(p.wc().lo(), m.wc().lo());
    assert_eq!(p.wc().hi(), m.wc().hi());
    let one: Band<()> = x.apply(ElemFn::Pow(0)).unwrap();
    wc_is(&one, "1", "1");
}

#[test]
fn disc_radius_is_euclidean() {
    let s = Source::design_disc(id("pos"), d("1"));
    let b: Band<()> = Band::from_disc(d("0"), &s, &d("3"), &d("4"), one());
    assert_eq!(b.disc_coefficients(&id("pos")), Some((d("3"), d("4"))));
    assert_eq!(b.disc_coefficients(&id("none")), None);
    assert_eq!(b.coefficient(&id("pos")), d("0"));
    wc_is(&b, "-5", "5");
}

#[test]
fn sens_ordered_by_magnitude() {
    let a = boxed("1", "a", "0.1");
    let b = boxed("2", "b", "0.3");
    let c = boxed("0", "c", "0.2");
    let s = a.add(&b).unwrap().sub(&c).unwrap().sens();
    let ids: Vec<_> = s.iter().map(|x| x.source.clone()).collect();
    assert_eq!(ids, vec![id("b"), id("c"), id("a")]);
    assert_eq!(s[1].s, d("-0.2"));
}

#[test]
fn distribution_never_changes_wc() {
    let s1 = Source::design_box(id("a"), d("0.1"));
    let s2 = Source::design_box(id("a"), d("0.1")).with_dist(Dist::Norm { k: d("3") });
    let b1: Band<()> = Band::from_source(d("1"), &s1, one());
    let b2: Band<()> = Band::from_source(d("1"), &s2, one());
    assert_eq!(b1.wc().lo(), b2.wc().lo());
    assert_eq!(b1.wc().hi(), b2.wc().hi());
}

fn table(srcs: &[Source]) -> SourceTable {
    let mut t = SourceTable::new();
    for s in srcs {
        t.insert(s.clone());
    }
    t
}

#[test]
fn stat_rss_of_norm_sources() {
    // two 3-sigma sources of 0.3 and 0.4: sigma 0.1, 0.133..; 3*sqrt(...) = 0.5
    let sa = Source::design_box(id("a"), d("0.3")).with_dist(Dist::Norm { k: d("3") });
    let sb = Source::design_box(id("b"), d("0.4")).with_dist(Dist::Norm { k: d("3") });
    let x: Band<()> = Band::from_source(d("1"), &sa, one())
        .add(&Band::from_source(d("0"), &sb, one()))
        .unwrap();
    let t = table(&[sa.clone(), sb.clone()]);
    let st = x.stat(Some(&d("3")), &t).unwrap();
    assert_eq!((st.lo(), st.hi()), (&d("0.5"), &d("1.5")));
    // correlated: partials add before squaring: 3 * (0.1 + 0.4/3) = 0.7
    let mut t2 = t.clone();
    t2.correlate(correlate(&[id("a"), id("b")]));
    let st2 = x.stat(Some(&d("3")), &t2).unwrap();
    assert_eq!((st2.lo(), st2.hi()), (&d("0.3"), &d("1.7")));
}

#[test]
fn stat_refusals_without_distribution_or_confidence() {
    let sa = Source::design_box(id("a"), d("0.3"));
    let x: Band<()> = Band::from_source(d("1"), &sa, one());
    let t = table(std::slice::from_ref(&sa));
    let e = x.stat(Some(&d("3")), &t).unwrap_err();
    assert_eq!(e.code(), Some("R25409 stat_without_distribution"));
    let e = x.stat(None, &t).unwrap_err();
    assert_eq!(e.code(), Some("R25412 rss_confidence_missing"));
}

#[test]
fn stat_refuses_a_ksigma_on_an_asymmetric_law() {
    let sa = Source::design_box(id("a"), d("0.3"));
    let x: Band<()> = Band::from_source(d("1"), &sa, one());
    let sl = Source::design_box(id("a"), d("0.3")).with_dist(Dist::LogNorm { k: d("3") });
    let e = x.stat(Some(&d("3")), &table(&[sl])).unwrap_err();
    assert_eq!(e.code(), Some("R25411 ksigma_on_asymmetric"));
}

#[test]
fn stat_refuses_a_truncated_law_off_centre() {
    let sa = Source::design_box(id("a"), d("0.3"));
    let x: Band<()> = Band::from_source(d("1"), &sa, one());
    let off = Dist::Trunc(Box::new(Dist::Norm { k: d("3") }), iv("-0.5", "1"));
    let so = Source::design_box(id("a"), d("0.3")).with_dist(off);
    assert!(x.stat(Some(&d("3")), &table(&[so])).is_err());
}

#[test]
fn stat_bound_only_terms_shift() {
    let sa = Source::design_box(id("a"), d("0.3")).with_dist(Dist::Norm { k: d("3") });
    let sb = Source::design_box(id("alpha"), d("0.2")).bound_only();
    let x: Band<()> = Band::from_source(d("1"), &sa, one())
        .add(&Band::from_source(d("0"), &sb, one()))
        .unwrap();
    let st = x.stat(Some(&d("3")), &table(&[sa, sb])).unwrap();
    assert_eq!((st.lo(), st.hi()), (&d("0.5"), &d("1.5")));
}

#[test]
fn stat_uniform() {
    // uniform bound 0.3: sigma = 0.3/sqrt(3); 3 sigma = 0.3*sqrt(3)
    let sa = Source::design_box(id("a"), d("0.3")).with_dist(Dist::Uniform);
    let x: Band<()> = Band::from_source(d("0"), &sa, one());
    let st = x.stat(Some(&d("3")), &table(&[sa])).unwrap();
    assert!(st.hi() >= &d("0.51961524227066318") && st.hi() <= &d("0.51961524227066319"));
}

#[test]
fn quantile_not_in_profile_v0_1() {
    let sa = Source::design_box(id("a"), d("0.3")).with_dist(Dist::Norm { k: d("3") });
    let x: Band<()> = Band::from_source(d("0"), &sa, one());
    assert!(matches!(
        x.q(d("0.9987"), &table(&[sa])),
        Err(BandError::QuantileNotInProfile)
    ));
}

#[test]
fn coefficient_gives_k35_swing() {
    // d = 4, term band width 0.04 (bound 0.02): swing 2|a_k| = 0.16
    let t = boxed("0", "term", "0.02");
    let slack = t.scale(&d("4"));
    assert_eq!(slack.coefficient(&id("term")), d("0.08"));
    assert_eq!(slack.coefficient(&id("absent")), d("0"));
}

#[test]
fn compare_witness_and_outcomes() {
    let i = BandExpr::leaf(boxed("0.02", "i", "0.002"));
    match compare(&i, CmpOp::Le, &d("0.021")).unwrap() {
        Verdict::Refuted { point, value } => {
            assert_eq!(value, d("0.022"));
            assert_eq!(point, vec![(id("i"), d("1"))]);
        }
        v => panic!("{v:?}"),
    }
    assert!(matches!(
        compare(&i, CmpOp::Le, &d("0.022")).unwrap(),
        Verdict::Proved
    ));
    let e = BandExpr::leaf(Band::enclosure(&iv("0.018", "0.022"), one()));
    assert!(matches!(
        compare(&e, CmpOp::Le, &d("0.021")).unwrap(),
        Verdict::Unproved(_)
    ));
    let w = compare_within(&i, &iv("0", "0.0215")).unwrap();
    assert!(matches!(w, Verdict::Refuted { .. }));
}

#[test]
fn compare_reevaluates_nonlinear_expression_at_witness() {
    // y = x*x, x = 1 +/- 1: wc of y is wide (remainder), but at p+ (e=1) y = 4 exactly.
    let x = BandExpr::leaf(boxed("1", "x", "1"));
    let y = BandExpr::mul(x.clone(), x);
    match compare(&y, CmpOp::Le, &d("3.9")).unwrap() {
        Verdict::Refuted { value, .. } => assert_eq!(value, d("4")),
        v => panic!("{v:?}"),
    }
}

#[test]
fn narrowing_predicate() {
    let old = boxed("10", "l", "2");
    let new = boxed("10.5", "l", "1");
    let zero = iv("0", "0");
    let all = SourceBox::new(vec![]);
    assert!(narrows_ok(&new, &old, &zero, &zero, &all).is_ok());
    // widening breaches
    let wide = boxed("10", "l", "3");
    let e = narrows_ok(&wide, &old, &zero, &zero, &all).unwrap_err();
    assert_eq!(e.code(), "R26330 narrow_not_enclosed");
    // a shift outside, rescued by instrument resolution
    let shifted = Band::<()>::enclosure(&iv("11.9", "12.2"), one());
    let olde = Band::<()>::enclosure(&iv("8", "12"), one());
    assert!(narrows_ok(&shifted, &olde, &zero, &zero, &all).is_err());
    assert!(
        narrows_ok(
            &shifted,
            &olde,
            &iv("-0.1", "0.1"),
            &iv("-0.1", "0.1"),
            &all
        )
        .is_ok()
    );
    // pointwise: new slope differs from old; holds only on a covered sub-box
    let old2 = boxed("0", "x", "1");
    let new2 = boxed("0", "x", "2");
    assert!(narrows_ok(&new2, &old2, &zero, &iv("-0.5", "0.5"), &all).is_err());
    let sub = SourceBox::new(vec![(id("x"), iv("-0.5", "0.5"))]);
    assert!(narrows_ok(&new2, &old2, &zero, &iv("-0.5", "0.5"), &sub).is_ok());
    let esc = SourceBox::new(vec![(id("x"), iv("-2", "0.5"))]);
    assert!(matches!(
        narrows_ok(&new2, &old2, &zero, &zero, &esc),
        Err(NarrowBreach::EscapesEnvelope { .. })
    ));
}

#[test]
fn drift_is_indexed_by_life() {
    let a: Band<()> = drift(iv("0", "0.02"), &iv("0", "80000"), one());
    let b: Band<()> = drift(iv("0", "0.04"), &iv("0", "80000"), one());
    wc_is(&a, "0", "0.02");
    // both read the one life axis: b - 2a cancels
    wc_is(&b.sub(&a.scale(&d("2"))).unwrap(), "0", "0");
}

#[test]
fn linear_from_partials() {
    let a = boxed("1", "a", "0.1");
    let b = boxed("2", "b", "0.2");
    let y: Band<()> = Band::linear(d("5"), &[(a, d("2")), (b, d("-1"))], d("0.01"), one());
    assert_eq!(y.nominal(), d("5"));
    assert_eq!(y.coefficient(&id("a")), d("0.2"));
    assert_eq!(y.coefficient(&id("b")), d("-0.2"));
    wc_is(&y, "4.59", "5.41");
}

#[test]
fn pi_powers_mix_soundly() {
    let a: Band<()> = Band::exact(Exact::pi(1), one());
    let b: Band<()> = Band::exact(d("1"), one());
    let w = a.add(&b).unwrap().wc();
    assert!(w.lo() <= &d("4.1415926535897933") && w.hi() >= &d("4.1415926535897932"));
}

#[test]
fn source_id_keeps_instance_and_site() {
    let s = SourceId::new("u1", "vout");
    assert_eq!((s.instance(), s.site()), ("u1", "vout"));
}

#[test]
fn an_authored_source_cancels_with_itself() {
    // an authored interval is a design source under its own id: it cancels with itself
    let a = Source::authored(id("auth"), d("0.5"));
    let ba: Band<()> = Band::from_source(d("2"), &a, one());
    wc_is(&ba, "1.5", "2.5");
    wc_is(&ba.sub(&ba).unwrap(), "0", "0");
}

#[test]
fn an_authored_interval_is_a_fresh_band() {
    let au: Band<()> = Band::authored(id("auth2"), &iv("1", "3"), one());
    wc_is(&au, "1", "3");
}

#[test]
fn an_enclosure_source_never_cancels() {
    // an enclosure source enters the remainder and never cancels
    let e = Source::enclosure(id("enc"), d("0.5"));
    let be: Band<()> = Band::from_source(d("2"), &e, one());
    wc_is(&be.sub(&be).unwrap(), "-1", "1");
}

#[test]
fn a_correlation_group_sorts_and_dedups_members() {
    let g = correlate(&[id("b"), id("a"), id("b")]);
    assert_eq!(g.members(), &[id("a"), id("b")]);
}

#[test]
fn expr_neg_flips_witness_side() {
    let x = BandExpr::neg(BandExpr::leaf(boxed("2", "n", "1")));
    // -x in -3..=-1; -x <= -2 refuted at p+ where the coefficient -1 gives e = -1
    match compare(&x, CmpOp::Le, &d("-2")).unwrap() {
        Verdict::Refuted { point, value } => {
            assert_eq!(value, d("-1"));
            assert_eq!(point, vec![(id("n"), d("-1"))]);
        }
        v => panic!("{v:?}"),
    }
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
