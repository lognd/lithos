//! IC-NUM `Exact`: construction, arithmetic, pi powers, order, the decimal round trip (lithos 4.2).

use regolith_num::{Exact, NumError};

fn d(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

#[test]
fn decimal_literals_are_exact_rationals() {
    assert_eq!(d("0.1"), Exact::ratio(1, 10).unwrap());
    assert_eq!(d("3.3"), Exact::ratio(33, 10).unwrap());
    assert_eq!(d("1e-9"), Exact::ratio(1, 1_000_000_000).unwrap());
    assert_eq!(d("2.5E3"), Exact::from_int(2500));
    assert_eq!(d("-0.5"), Exact::ratio(-1, 2).unwrap());
    assert_eq!(d("115_200"), Exact::from_int(115_200));
    assert_eq!(d("0.000_001"), Exact::ratio(1, 1_000_000).unwrap());
    assert_eq!(d("0"), Exact::zero());
    assert_eq!(d("-0"), Exact::zero());
    assert_eq!(d("0.0"), Exact::zero());
    // 0.1 + 0.2 == 0.3 exactly: a decimal is never a binary float.
    assert_eq!(d("0.1").checked_add(&d("0.2")).unwrap(), d("0.3"));
}

#[test]
fn decimal_syntax_errors() {
    for bad in [
        "", "-", "1.", ".5", "1e", "1e+", "007", "1__0", "_1", "1_", "1.5.2", "abc", "1/3", "0x10",
        "+-1", "1 ", "nan", "inf",
    ] {
        assert!(
            matches!(Exact::from_decimal(bad), Err(NumError::Syntax(_))),
            "{bad:?} must be a syntax error"
        );
    }
    // A leading `+` is legal (signed offsets), as are huge exponents.
    assert_eq!(d("+2"), Exact::from_int(2));
    assert_eq!(d("1e40").checked_mul(&d("1e-40")).unwrap(), Exact::one());
}

#[test]
fn ratio_normalises_to_lowest_terms() {
    assert_eq!(Exact::ratio(6, -4).unwrap(), Exact::ratio(-3, 2).unwrap());
    assert_eq!(Exact::ratio(0, 7).unwrap(), Exact::zero());
    assert_eq!(Exact::ratio(1, 0), Err(NumError::DivisionByZero));
}

#[test]
fn arithmetic() {
    let a = Exact::ratio(1, 3).unwrap();
    let b = Exact::ratio(1, 6).unwrap();
    assert_eq!(a.checked_add(&b).unwrap(), Exact::ratio(1, 2).unwrap());
    assert_eq!(a.checked_sub(&b).unwrap(), b);
    assert_eq!(a.checked_mul(&b).unwrap(), Exact::ratio(1, 18).unwrap());
    assert_eq!(a.checked_div(&b).unwrap(), Exact::from_int(2));
    assert_eq!(a.checked_div(&Exact::zero()), Err(NumError::DivisionByZero));
    assert_eq!(-a.clone(), Exact::ratio(-1, 3).unwrap());
    assert_eq!(Exact::from_int(-7).signum(), -1);
    assert!(Exact::zero().is_zero());
}

#[test]
fn big_values_do_not_overflow() {
    let big = d("123456789012345678901234567890");
    let sq = big.checked_mul(&big).unwrap();
    assert_eq!(sq.checked_div(&big).unwrap(), big);
}

#[test]
fn pi_powers() {
    // 15deg = pi/12 rad: exact, pi^1.
    let deg = Exact::ratio(1, 180)
        .unwrap()
        .checked_mul(&Exact::pi(1))
        .unwrap();
    let a = Exact::from_int(15).checked_mul(&deg).unwrap();
    assert_eq!(
        a,
        Exact::ratio(1, 12)
            .unwrap()
            .checked_mul(&Exact::pi(1))
            .unwrap()
    );
    assert_eq!(a.pi_pow(), 1);
}

#[test]
fn angular_frequency_is_pi_power_one() {
    // 2*pi*50 = 100*pi.
    let w = Exact::from_int(2)
        .checked_mul(&Exact::pi(1))
        .unwrap()
        .checked_mul(&Exact::from_int(50))
        .unwrap();
    assert_eq!(w.pi_pow(), 1);
}

#[test]
fn pi_power_rules() {
    let deg = Exact::ratio(1, 180)
        .unwrap()
        .checked_mul(&Exact::pi(1))
        .unwrap();
    // pi / pi = 1, pi^0.
    assert_eq!(
        Exact::pi(1).checked_div(&Exact::pi(1)).unwrap(),
        Exact::one()
    );
    // Mixed pi powers are not exact (R25220 pi_powers_inexact at the caller).
    assert_eq!(Exact::one().checked_add(&deg), Err(NumError::MixedPiPowers));
    assert_eq!(Exact::one().checked_sub(&deg), Err(NumError::MixedPiPowers));
    // Zero carries no pi power, so it adds to anything.
    assert_eq!(Exact::zero().checked_add(&deg).unwrap(), deg);
    assert_eq!(Exact::zero().checked_mul(&deg).unwrap(), Exact::zero());
    assert_eq!(Exact::zero().checked_mul(&deg).unwrap().pi_pow(), 0);
    // pi power overflow is an error, never a wrap.
    assert_eq!(
        Exact::pi(i16::MAX).checked_mul(&Exact::pi(1)),
        Err(NumError::PiPowerOverflow)
    );
}

#[test]
fn powers_and_roots() {
    let x = Exact::ratio(4, 9).unwrap();
    assert_eq!(
        x.checked_pow_ratio(1, 2).unwrap(),
        Exact::ratio(2, 3).unwrap()
    );
    assert_eq!(
        x.checked_pow_ratio(-3, 2).unwrap(),
        Exact::ratio(27, 8).unwrap()
    );
    assert_eq!(
        x.checked_pow_ratio(2, 1).unwrap(),
        Exact::ratio(16, 81).unwrap()
    );
    assert_eq!(x.checked_pow_ratio(0, 1).unwrap(), Exact::one());
    assert_eq!(
        Exact::from_int(1000).checked_pow_ratio(1, 2),
        Err(NumError::NotExact)
    );
    assert_eq!(
        Exact::from_int(-8).checked_pow_ratio(1, 3).unwrap(),
        Exact::from_int(-2)
    );
    assert_eq!(
        Exact::from_int(-4).checked_pow_ratio(1, 2),
        Err(NumError::NotExact)
    );
    assert_eq!(
        Exact::zero().checked_pow_ratio(-1, 1),
        Err(NumError::DivisionByZero)
    );
    assert_eq!(Exact::pi(2).checked_pow_ratio(1, 2).unwrap(), Exact::pi(1));
    assert_eq!(
        Exact::pi(1).checked_pow_ratio(1, 2),
        Err(NumError::NotExact)
    );
    assert_eq!(
        Exact::pi(1).checked_pow_ratio(-2, 1).unwrap(),
        Exact::pi(-2)
    );
}

#[test]
fn order_is_total_across_pi_powers() {
    let pi = Exact::pi(1);
    assert!(d("3.14159") < pi);
    assert!(pi < d("3.1416"));
    assert!(Exact::pi(-1) < d("0.3184"));
    assert!(Exact::pi(-1) > d("0.3183"));
    assert!(Exact::pi(2) > d("9.8696"));
    assert!(Exact::pi(2) < d("9.8697"));
    assert!(-pi.clone() < Exact::zero());
    assert!(Exact::ratio(1, 3).unwrap() < Exact::ratio(1, 2).unwrap());
    assert!(d("-2") < d("-1"));
    let mut v = vec![pi.clone(), d("3"), d("-1"), Exact::pi(-1), d("4")];
    v.sort();
    assert_eq!(v, vec![d("-1"), Exact::pi(-1), d("3"), pi, d("4")]);
}

#[test]
fn shortest_decimal() {
    for (x, s) in [
        (Exact::ratio(1, 10).unwrap(), "0.1"),
        (Exact::ratio(-1, 8).unwrap(), "-0.125"),
        (Exact::from_int(115_200), "115200"),
        (Exact::zero(), "0"),
        (d("1e-9"), "0.000000001"),
        (d("2.50"), "2.5"),
        (d("1e3"), "1000"),
    ] {
        assert_eq!(x.to_shortest_decimal().unwrap(), s);
    }
    assert_eq!(
        Exact::ratio(1, 3).unwrap().to_shortest_decimal(),
        Err(NumError::NotDecimal)
    );
    assert_eq!(
        Exact::pi(1).to_shortest_decimal(),
        Err(NumError::NotDecimal)
    );
}

/// Deterministic generator: no `rand` dependency, same sequence on every host.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn digits(&mut self, n: u64) -> String {
        (0..n)
            .map(|_| char::from(b'0' + u8::try_from(self.next() % 10).unwrap()))
            .collect()
    }
}

/// Canonical decimal strings: no leading zero, no trailing fractional zero, no exponent, no `-0`.
fn canonical(g: &mut Lcg) -> String {
    let int_len = g.next() % 25;
    let mut int = if int_len == 0 {
        "0".to_owned()
    } else {
        format!("{}{}", 1 + g.next() % 9, g.digits(int_len - 1))
    };
    let frac_len = g.next() % 25;
    let mut s = String::new();
    if frac_len > 0 {
        let frac = format!("{}{}", g.digits(frac_len - 1), 1 + g.next() % 9);
        int = format!("{int}.{frac}");
    }
    if int != "0" && g.next().is_multiple_of(2) {
        s.push('-');
    }
    s.push_str(&int);
    s
}

#[test]
fn decimal_round_trip_both_directions_10k() {
    let mut g = Lcg(1);
    for _ in 0..10_000 {
        let s = canonical(&mut g);
        let x = Exact::from_decimal(&s).unwrap();
        let back = x.to_shortest_decimal().unwrap();
        assert_eq!(back, s, "to_shortest_decimal(from_decimal(s)) == s");
        assert_eq!(
            Exact::from_decimal(&back).unwrap(),
            x,
            "from_decimal(to_shortest_decimal(x)) == x"
        );
    }
}

#[test]
fn non_canonical_spellings_print_canonically() {
    for (s, c) in [
        ("0.50", "0.5"),
        ("5e-1", "0.5"),
        ("1_000", "1000"),
        ("+3.0", "3"),
        ("-0.0", "0"),
        ("12.5e2", "1250"),
    ] {
        assert_eq!(d(s).to_shortest_decimal().unwrap(), c);
    }
}

#[test]
fn round_trip_of_arithmetic_results() {
    // Every finite-decimal Exact prints and parses back to itself.
    let mut g = Lcg(7);
    for _ in 0..2_000 {
        let a = Exact::from_decimal(&canonical(&mut g)).unwrap();
        let b = Exact::from_decimal(&canonical(&mut g)).unwrap();
        for x in [
            a.checked_add(&b).unwrap(),
            a.checked_sub(&b).unwrap(),
            a.checked_mul(&b).unwrap(),
        ] {
            let s = x.to_shortest_decimal().unwrap();
            assert_eq!(Exact::from_decimal(&s).unwrap(), x);
        }
    }
}
