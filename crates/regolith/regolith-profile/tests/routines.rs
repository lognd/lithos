//! Monotone bisection, quantiles, table interpolation (lithos 4.7).

use regolith_num::{Exact, Interval};
use regolith_profile::{
    Bound, Method, ProfileError, Table, bisect_monotone, interpolate, quantile,
};
use regolith_uncertain::Dist;

fn q(n: i64, d: i64) -> Exact {
    Exact::ratio(n, d).unwrap()
}

fn i(n: i64) -> Exact {
    Exact::from_int(n)
}

fn dec(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

fn iv(a: Exact, b: Exact) -> Interval<Exact> {
    Interval::new(a, b).unwrap()
}

fn is_point(x: &Interval<Exact>, v: &Exact) -> bool {
    x.lo() == v && x.hi() == v
}

fn sq_minus_two(x: &Interval<Exact>) -> Interval<Exact> {
    // x^2 - 2 on a non-negative interval (monotone there).
    let lo = x
        .lo()
        .checked_mul(x.lo())
        .unwrap()
        .checked_sub(&i(2))
        .unwrap();
    let hi = x
        .hi()
        .checked_mul(x.hi())
        .unwrap()
        .checked_sub(&i(2))
        .unwrap();
    iv(lo, hi)
}

#[test]
fn bisection_encloses_sqrt2_at_2_pow_minus_64() {
    let r = bisect_monotone(&sq_minus_two, iv(i(1), i(2)), 64).unwrap();
    let sqrt2_lo = dec("1.41421356237309504880168872420969807856");
    let sqrt2_hi = dec("1.41421356237309504880168872420969807857");
    assert!(r.lo() <= &sqrt2_lo && &sqrt2_hi <= r.hi());
    let w = r.hi().checked_sub(r.lo()).unwrap();
    let two64 = Exact::from_int(2).checked_pow_ratio(64, 1).unwrap();
    assert_eq!(w, Exact::one().checked_div(&two64).unwrap());
}

#[test]
fn bisection_decreasing_and_exact_hit() {
    let f = |x: &Interval<Exact>| {
        iv(
            i(3).checked_sub(x.hi()).unwrap(),
            i(3).checked_sub(x.lo()).unwrap(),
        )
    };
    // mid 4 -> -1 (b side), mid 2 -> 1 (a side), mid 3 -> exact 0: the point.
    let r = bisect_monotone(&f, iv(i(0), i(8)), 64).unwrap();
    assert!(is_point(&r, &i(3)));
}

#[test]
fn bisection_step_count_is_the_bound() {
    let r = bisect_monotone(&sq_minus_two, iv(i(1), i(2)), 3).unwrap();
    // 1..2 -> 1..1.5 -> 1.25..1.5 -> 1.375..1.5
    assert_eq!(*r.lo(), q(11, 8));
    assert_eq!(*r.hi(), q(3, 2));
}

#[test]
fn bisection_with_no_steps_returns_the_bracket() {
    let r0 = bisect_monotone(&sq_minus_two, iv(i(1), i(2)), 0).unwrap();
    assert_eq!((r0.lo(), r0.hi()), (&i(1), &i(2)));
}

#[test]
fn bisection_unbracketed_is_refused() {
    let e = bisect_monotone(&sq_minus_two, iv(i(2), i(3)), 8).unwrap_err();
    assert_eq!(e, ProfileError::NotBracketed);
}

#[test]
fn bisection_indeterminate_midpoint_stops() {
    // A residual whose enclosure at a point is wide: [x - 1, x + 1] - 5.
    let f = |x: &Interval<Exact>| {
        iv(
            x.lo().checked_sub(&i(6)).unwrap(),
            x.hi().checked_sub(&i(4)).unwrap(),
        )
    };
    // f(0) < 0, f(16) > 0; mid 8 -> [2,4] > 0 so b = 8; mid 4 -> [-2, 0] contains 0: stop.
    let r = bisect_monotone(&f, iv(i(0), i(16)), 64).unwrap();
    assert_eq!((r.lo(), r.hi()), (&i(0), &i(8)));
}

#[test]
fn quantile_uniform_is_exact() {
    let r = quantile(&Dist::Uniform, q(1, 4)).unwrap();
    assert!(is_point(&r, &q(-1, 2)));
    assert!(is_point(&quantile(&Dist::Uniform, i(0)).unwrap(), &i(-1)));
    assert!(is_point(&quantile(&Dist::Uniform, i(1)).unwrap(), &i(1)));
}

#[test]
fn quantile_truncated_uniform() {
    let d = Dist::Trunc(Box::new(Dist::Uniform), iv(i(0), q(1, 2)));
    assert!(is_point(&quantile(&d, q(1, 2)).unwrap(), &q(1, 4)));
    let dd = Dist::Trunc(Box::new(d), iv(q(-1, 2), q(1, 4)));
    // uniform on 0..=1/4
    assert!(is_point(&quantile(&dd, q(1, 2)).unwrap(), &q(1, 8)));
}

#[test]
fn quantile_refusals() {
    assert_eq!(
        quantile(&Dist::Uniform, q(3, 2)).unwrap_err(),
        ProfileError::ProbabilityOutOfRange
    );
    assert_eq!(
        quantile(&Dist::Uniform, q(-1, 2)).unwrap_err(),
        ProfileError::ProbabilityOutOfRange
    );
    for d in [
        Dist::Norm { k: i(3) },
        Dist::LogNorm { k: i(3) },
        Dist::Trunc(Box::new(Dist::Norm { k: i(3) }), iv(i(0), i(1))),
    ] {
        assert_eq!(
            quantile(&d, q(1, 2)).unwrap_err(),
            ProfileError::NotInProfile("quantile")
        );
    }
}

fn square_table(bound: Option<Bound>) -> Table {
    Table::new(
        vec![i(0), i(1), i(2)],
        vec![i(0), i(1), i(4)],
        Method::Linear,
        bound,
    )
    .unwrap()
}

#[test]
fn interpolate_curvature_bound() {
    let t = square_table(Some(Bound::Curvature(i(2))));
    let r = interpolate(&t, &q(1, 2)).unwrap();
    assert_eq!((r.lo(), r.hi()), (&q(1, 4), &q(3, 4)));
    let r = interpolate(&t, &q(3, 2)).unwrap();
    // lin 5/2, rem 2 * 1/2 * 1/2 / 2 = 1/4; true 9/4
    assert_eq!((r.lo(), r.hi()), (&q(9, 4), &q(11, 4)));
}

#[test]
fn interpolate_lipschitz_bound() {
    let t = square_table(Some(Bound::Lipschitz(i(4))));
    let r = interpolate(&t, &q(1, 2)).unwrap();
    assert_eq!((r.lo(), r.hi()), (&i(-1), &i(2)));
}

#[test]
fn interpolate_knot_is_a_point() {
    let t = square_table(Some(Bound::Lipschitz(i(4))));
    assert!(is_point(&interpolate(&t, &i(1)).unwrap(), &i(1)));
    assert!(is_point(&interpolate(&t, &i(2)).unwrap(), &i(4)));
    assert!(is_point(&interpolate(&t, &i(0)).unwrap(), &i(0)));
}

#[test]
fn interpolate_refusals() {
    assert_eq!(
        interpolate(&square_table(None), &q(1, 2)).unwrap_err(),
        ProfileError::BoundMissing
    );
}

#[test]
fn interpolate_outside_the_domain_is_refused() {
    let t = square_table(Some(Bound::Lipschitz(i(4))));
    assert_eq!(
        interpolate(&t, &i(3)).unwrap_err(),
        ProfileError::OutOfDomain
    );
    assert_eq!(
        interpolate(&t, &i(-1)).unwrap_err(),
        ProfileError::OutOfDomain
    );
}

#[test]
fn interpolate_breaking_the_bound_is_refused() {
    // Slope 3 between knots 1 and 2 breaks a Lipschitz bound of 2.
    let t = square_table(Some(Bound::Lipschitz(i(2))));
    assert_eq!(
        interpolate(&t, &q(3, 2)).unwrap_err(),
        ProfileError::BoundViolated
    );
}

#[test]
fn table_shape_refusals() {
    let lin = Method::Linear;
    assert!(matches!(
        Table::new(vec![i(0)], vec![i(0)], lin, None),
        Err(ProfileError::TableShape(_))
    ));
    assert!(matches!(
        Table::new(vec![i(0), i(1)], vec![i(0)], lin, None),
        Err(ProfileError::TableShape(_))
    ));
    assert!(matches!(
        Table::new(vec![i(0), i(0)], vec![i(0), i(1)], lin, None),
        Err(ProfileError::TableShape(_))
    ));
    assert!(matches!(
        Table::new(
            vec![i(0), i(1)],
            vec![i(0), i(1)],
            lin,
            Some(Bound::Lipschitz(i(-1)))
        ),
        Err(ProfileError::TableShape(_))
    ));
}

#[test]
fn table_keeps_its_method() {
    let t = square_table(None);
    assert_eq!(Table::method(&t), Method::Linear);
}
