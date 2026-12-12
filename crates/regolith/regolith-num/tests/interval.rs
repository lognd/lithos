//! IC-NUM intervals, outward rounding, interval-vs-number comparison, the mode enum (lithos 4.2).

use regolith_num::{Cmp, Dyadic, Exact, Interval, Mode, NumError, compare_le, round_outward};

fn d(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

fn iv(lo: &str, hi: &str) -> Interval<Exact> {
    Interval::new(d(lo), d(hi)).unwrap()
}

#[test]
fn interval_is_closed_and_ordered() {
    assert_eq!(
        Interval::new(d("2"), d("1")).err(),
        Some(NumError::InvertedInterval)
    );
    let x = iv("1", "2");
    assert_eq!(x.lo(), &d("1"));
    assert_eq!(x.hi(), &d("2"));
    assert!(x.contains(&d("1")));
    assert!(x.contains(&d("2")));
    assert!(x.contains(&d("1.5")));
    assert!(!x.contains(&d("2.000001")));
    assert!(iv("1.2", "1.8").within(&x));
    assert!(x.within(&x));
    assert!(!iv("0.9", "1.8").within(&x));
    assert!(x.overlaps(&iv("2", "3")));
    assert!(!x.overlaps(&iv("2.1", "3")));
    let p = Interval::point(d("4"));
    assert!(p.contains(&d("4")));
}

#[test]
fn compare_le_reads_every_point() {
    // Holds when hi <= c.
    assert_eq!(compare_le(&iv("1", "2"), &d("2")), Cmp::Holds);
    // Fails when lo > c, witness lo.
    assert_eq!(compare_le(&iv("3", "4"), &d("2")), Cmp::Fails(d("3")));
    // Otherwise indeterminate.
    assert_eq!(compare_le(&iv("1", "3"), &d("2")), Cmp::Indeterminate);
}

#[test]
fn mode_enum() {
    let all = [Mode::Trap, Mode::Wrap, Mode::Sat];
    assert_eq!(all.len(), 3);
    assert_ne!(Mode::Trap, Mode::Sat);
}

/// Deterministic generator.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

fn width(x: &Interval<Dyadic>) -> Exact {
    x.hi().to_exact().checked_sub(&x.lo().to_exact()).unwrap()
}

#[test]
fn round_outward_contains_x_and_is_tight() {
    let mut g = Lcg(3);
    for _ in 0..2_000 {
        let num = i64::try_from(g.next()).unwrap() - (1 << 30);
        let den = i64::try_from(g.next() % 100_000).unwrap() + 1;
        let x = Exact::ratio(num, den).unwrap();
        for prec in [1_u32, 8, 53, 256] {
            let r = round_outward(&x, prec);
            let lo = r.lo().to_exact();
            let hi = r.hi().to_exact();
            assert!(
                lo <= x && x <= hi,
                "{x:?} not in [{lo:?}, {hi:?}] at {prec}"
            );
            // Relative width bound: hi - lo <= |x| * 2^(1-prec) (one ulp of a prec-bit mantissa).
            let bound = x.checked_mul(&Exact::from_int(2)).unwrap();
            let bound = if bound.signum() < 0 { -bound } else { bound };
            let mut scale = Exact::one();
            for _ in 0..prec {
                scale = scale.checked_mul(&Exact::ratio(1, 2).unwrap()).unwrap();
            }
            assert!(
                width(&r) <= bound.checked_mul(&scale).unwrap(),
                "{x:?} too wide at {prec}"
            );
        }
    }
}

#[test]
fn round_outward_of_dyadic_is_a_point() {
    for s in ["0", "0.375", "-12", "1024", "-0.0078125"] {
        let r = round_outward(&d(s), 64);
        assert_eq!(r.lo().to_exact(), d(s));
        assert_eq!(r.hi().to_exact(), d(s));
    }
    // 0.1 is not dyadic: the interval is strict.
    let r = round_outward(&d("0.1"), 64);
    assert!(r.lo().to_exact() < d("0.1") && d("0.1") < r.hi().to_exact());
}

#[test]
fn round_outward_encloses_pi_powers() {
    // 100-digit bounds: pi_lo < pi < pi_hi.
    let pi_lo = d(
        "3.1415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679",
    );
    let pi_hi = d(
        "3.1415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170680",
    );
    let r = round_outward(&Exact::pi(1), 256);
    // Consistent with containing pi (lo < pi_hi, hi > pi_lo) and tight.
    assert!(r.lo().to_exact() < pi_hi && pi_lo < r.hi().to_exact());
    assert!(pi_lo.checked_sub(&r.lo().to_exact()).unwrap() < d("1e-70"));
    assert!(r.hi().to_exact().checked_sub(&pi_hi).unwrap() < d("1e-70"));
    assert!(width(&r) < d("1e-70"));
}

#[test]
fn round_outward_encloses_pi_multiples_and_inverses() {
    // -pi/12 (= -15deg) and 1/pi^2.
    let x = Exact::ratio(-1, 12)
        .unwrap()
        .checked_mul(&Exact::pi(1))
        .unwrap();
    let r = round_outward(&x, 64);
    assert!(
        r.lo().to_exact() < d("-0.2617993877991494")
            && r.lo().to_exact() > d("-0.2617993877991495")
    );
    assert!(r.hi().to_exact() > d("-0.2617993877991495"));
    let r = round_outward(&Exact::pi(-2), 64);
    assert!(
        r.lo().to_exact() < d("0.10132118364233778")
            && d("0.10132118364233777") < r.hi().to_exact()
    );
}

#[test]
fn round_outward_is_deterministic() {
    let a = round_outward(&Exact::pi(3), 128);
    let b = round_outward(&Exact::pi(3), 128);
    assert_eq!(a.lo(), b.lo());
    assert_eq!(a.hi(), b.hi());
}

#[test]
fn dyadic_values() {
    let r = round_outward(&d("0.375"), 8);
    assert_eq!(r.lo().mantissa_bits(), 2); // 3 * 2^-3
    assert_eq!(r.lo().exponent(), -3);
}
