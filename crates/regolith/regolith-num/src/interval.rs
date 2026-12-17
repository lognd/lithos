//! Dyadic rationals, closed intervals, outward rounding, the pi enclosure (lithos 4.2).

use std::cmp::Ordering;
use std::fmt;

use crate::big::{Int, Nat};
use crate::total::{abs, add, div, mul, sub};
use crate::{Exact, NumError};

/// `mant * 2^exp`, normalised: `mant` odd, or `mant == 0` with `exp == 0`.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Dyadic {
    mant: Int,
    exp: i32,
}

impl Dyadic {
    fn new(mant: Int, exp: i64) -> Dyadic {
        if mant.is_zero() {
            return Dyadic { mant, exp: 0 };
        }
        let tz = mant.mag().trailing_zeros();
        let mant = Int::new(mant.is_neg(), mant.mag().shr(tz));
        let exp = i32::try_from(exp + i64::try_from(tz).expect("bit count fits i64"))
            .expect("dyadic exponent fits i32");
        Dyadic { mant, exp }
    }

    /// The exact value.
    pub fn to_exact(&self) -> Exact {
        let one = Nat::from_u64(1);
        if self.exp >= 0 {
            Exact::from_parts(
                self.mant
                    .mul_nat(&one.shl(u64::from(self.exp.unsigned_abs()))),
                one,
                0,
            )
        } else {
            Exact::from_parts(
                self.mant.clone(),
                one.shl(u64::from(self.exp.unsigned_abs())),
                0,
            )
        }
    }

    /// Significant bits of the odd mantissa (`0` for zero).
    pub fn mantissa_bits(&self) -> u64 {
        self.mant.mag().bit_len()
    }

    /// The binary exponent.
    pub fn exponent(&self) -> i32 {
        self.exp
    }
}

impl Ord for Dyadic {
    fn cmp(&self, o: &Dyadic) -> Ordering {
        self.to_exact().cmp(&o.to_exact())
    }
}

impl PartialOrd for Dyadic {
    fn partial_cmp(&self, o: &Dyadic) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Debug for Dyadic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?}*2^{}",
            Exact::from_parts(self.mant.clone(), Nat::from_u64(1), 0),
            self.exp
        )
    }
}

/// A closed interval `lo..=hi` with `lo <= hi`. It has no `==` (lithos 4.2):
///
/// ```compile_fail
/// use regolith_num::{Exact, Interval};
/// let a = Interval::point(Exact::one());
/// let _ = a == a.clone();
/// ```
#[derive(Clone, Debug)]
pub struct Interval<T> {
    lo: T,
    hi: T,
}

impl<T: Ord> Interval<T> {
    /// `lo..=hi`.
    ///
    /// # Errors
    /// `NumError::InvertedInterval` when `lo > hi`.
    pub fn new(lo: T, hi: T) -> Result<Interval<T>, NumError> {
        if lo > hi {
            return Err(NumError::InvertedInterval);
        }
        Ok(Interval { lo, hi })
    }

    /// The lower end.
    pub fn lo(&self) -> &T {
        &self.lo
    }

    /// The upper end.
    pub fn hi(&self) -> &T {
        &self.hi
    }

    /// `lo <= x <= hi`.
    pub fn contains(&self, x: &T) -> bool {
        self.lo <= *x && *x <= self.hi
    }

    /// Every point of `self` is in `o`.
    pub fn within(&self, o: &Interval<T>) -> bool {
        o.lo <= self.lo && self.hi <= o.hi
    }

    /// The two share at least one point.
    pub fn overlaps(&self, o: &Interval<T>) -> bool {
        self.lo <= o.hi && o.lo <= self.hi
    }
}

impl<T: Ord + Clone> Interval<T> {
    /// The one-point interval `x..=x`.
    pub fn point(x: T) -> Interval<T> {
        Interval {
            lo: x.clone(),
            hi: x,
        }
    }

    /// The intersection; `None` when empty.
    pub fn meet(&self, o: &Interval<T>) -> Option<Interval<T>> {
        let lo = self.lo.clone().max(o.lo.clone());
        let hi = self.hi.clone().min(o.hi.clone());
        (lo <= hi).then_some(Interval { lo, hi })
    }
}

/// Outward arithmetic over pi-free rationals, every result rounded outward to `w` mantissa
/// bits at each end (lithos 4.7: a member rounds outward after every `+`, `-`, `*`, `/`).
/// The operands must be pi-free; `of` is the one entry that accepts a pi power.
impl Interval<Exact> {
    /// `-r..=r`.
    #[must_use]
    pub fn sym(r: &Exact) -> Interval<Exact> {
        Interval {
            lo: -r.clone(),
            hi: r.clone(),
        }
    }

    /// An enclosure of any `Exact`: the point when pi-free, else the outward pi bound at `w`
    /// bits.
    #[must_use]
    pub fn of(x: &Exact, w: u32) -> Interval<Exact> {
        if x.pi_pow() == 0 {
            Interval::point(x.clone())
        } else {
            let r = round_outward(x, w);
            Interval {
                lo: r.lo.to_exact(),
                hi: r.hi.to_exact(),
            }
        }
    }

    fn rounded(lo: &Exact, hi: &Exact, w: u32) -> Interval<Exact> {
        Interval {
            lo: round_outward(lo, w).lo.to_exact(),
            hi: round_outward(hi, w).hi.to_exact(),
        }
    }

    /// `self + o`, rounded outward to `w` bits.
    ///
    /// # Panics
    /// When an endpoint carries a pi power.
    #[must_use]
    pub fn add_outward(&self, o: &Interval<Exact>, w: u32) -> Interval<Exact> {
        Interval::rounded(&add(&self.lo, &o.lo), &add(&self.hi, &o.hi), w)
    }

    /// `self - o`, rounded outward to `w` bits.
    ///
    /// # Panics
    /// When an endpoint carries a pi power.
    #[must_use]
    pub fn sub_outward(&self, o: &Interval<Exact>, w: u32) -> Interval<Exact> {
        Interval::rounded(&sub(&self.lo, &o.hi), &sub(&self.hi, &o.lo), w)
    }

    /// `self * o`, rounded outward to `w` bits.
    ///
    /// # Panics
    /// When an endpoint carries a pi power.
    #[must_use]
    pub fn mul_outward(&self, o: &Interval<Exact>, w: u32) -> Interval<Exact> {
        let c = [
            mul(&self.lo, &o.lo),
            mul(&self.lo, &o.hi),
            mul(&self.hi, &o.lo),
            mul(&self.hi, &o.hi),
        ];
        let lo = c.iter().min().expect("four products");
        let hi = c.iter().max().expect("four products");
        Interval::rounded(lo, hi, w)
    }

    /// `self * k` for an exact pi-free `k`, rounded outward to `w` bits.
    ///
    /// # Panics
    /// When an endpoint or `k` carries a pi power.
    #[must_use]
    pub fn scale_outward(&self, k: &Exact, w: u32) -> Interval<Exact> {
        let (a, b) = (mul(&self.lo, k), mul(&self.hi, k));
        if k.signum() < 0 {
            Interval::rounded(&b, &a, w)
        } else {
            Interval::rounded(&a, &b, w)
        }
    }

    /// `max(|lo|, |hi|)`.
    #[must_use]
    pub fn mag(&self) -> Exact {
        abs(&self.lo).max(abs(&self.hi))
    }

    /// `(lo + hi) / 2`, exact.
    ///
    /// # Panics
    /// When an endpoint carries a pi power.
    #[must_use]
    pub fn mid(&self) -> Exact {
        div(&add(&self.lo, &self.hi), &Exact::from_int(2))
    }
}

/// The greatest dyadic with at most `p` mantissa bits that is `<= x` (`x` pi-free or not:
/// for a pi power the bound is outward, not correctly rounded).
///
/// # Panics
/// As `round_outward`.
#[must_use]
pub fn floor_bits(x: &Exact, p: u32) -> Dyadic {
    fit_bits(x, p, false)
}

/// The least dyadic with at most `p` mantissa bits that is `>= x`.
///
/// # Panics
/// As `round_outward`.
#[must_use]
pub fn ceil_bits(x: &Exact, p: u32) -> Dyadic {
    fit_bits(x, p, true)
}

/// `round_outward` keeps at most `p + 1` bits on a grid at least as fine as the `p`-bit grid;
/// moving the odd last bit one ulp outward lands on the `p`-bit floor (`up == false`) or
/// ceiling.
fn fit_bits(x: &Exact, p: u32, up: bool) -> Dyadic {
    let r = round_outward(x, p);
    let d = if up { r.hi } else { r.lo };
    if d.mantissa_bits() <= u64::from(p) {
        return d;
    }
    let e = d.exponent();
    let ulp = Exact::from_int(2)
        .checked_pow_ratio(e.abs(), 1)
        .expect("2^e");
    let ulp = if e >= 0 {
        ulp
    } else {
        div(&Exact::one(), &ulp)
    };
    let v = if up {
        add(&d.to_exact(), &ulp)
    } else {
        sub(&d.to_exact(), &ulp)
    };
    let r = round_outward(&v, p);
    debug_assert!(r.lo == r.hi, "value fits p bits");
    r.lo
}

/// Floor (`up == false`) or ceiling of the rational `v` to a dyadic with about `prec` bits.
fn round_rational(v: &Exact, prec: u32, up: bool) -> Dyadic {
    if v.is_zero() {
        return Dyadic::new(Int::default(), 0);
    }
    let la = i64::try_from(v.num().mag().bit_len()).expect("bit count fits i64");
    let lb = i64::try_from(v.den().bit_len()).expect("bit count fits i64");
    // |v| > 2^(e-1); the step 2^-s is at most |v| * 2^(1-prec).
    let e = la - lb;
    let s = i64::from(prec) - e;
    let (n, d) = if s >= 0 {
        (
            v.num().mul_nat(&Nat::from_u64(1).shl(s.unsigned_abs())),
            v.den().clone(),
        )
    } else {
        (v.num().clone(), v.den().shl(s.unsigned_abs()))
    };
    let m = if up { n.div_ceil(&d) } else { n.div_floor(&d) };
    Dyadic::new(m, -s)
}

/// `pi * 2^w` bounded by Machin's formula in fixed point; returns rational `[lo, hi]` around pi.
fn pi_bounds(w: u64) -> (Exact, Exact) {
    fn atan_inv(x: u64, w: u64) -> (Int, u64) {
        let one = Nat::from_u64(1).shl(w);
        let x2 = Nat::from_u64(x * x);
        let mut pow = Nat::from_u64(x);
        let mut sum = Int::default();
        let mut n = 0u64;
        loop {
            let t = one.divrem(&pow.mul(&Nat::from_u64(2 * n + 1))).0;
            if t.is_zero() {
                return (sum, n + 1);
            }
            let ti = Int::new(n % 2 == 1, t);
            sum = sum.add(&ti);
            pow = pow.mul(&x2);
            n += 1;
        }
    }
    let (a5, t5) = atan_inv(5, w);
    let (a239, t239) = atan_inv(239, w);
    let p = a5.mul(&Int::from_i64(16)).sub(&a239.mul(&Int::from_i64(4)));
    let err = Int::new(false, Nat::from_u64(16 * (t5 + 1) + 4 * (t239 + 1)));
    let den = Nat::from_u64(1).shl(w);
    (
        Exact::from_parts(p.sub(&err), den.clone(), 0),
        Exact::from_parts(p.add(&err), den, 0),
    )
}

/// Round `x` outward to a dyadic interval with `prec_bits` significant bits at each end. The
/// result contains `x`; it is a point when `x` is dyadic and fits. Non-zero pi powers are
/// enclosed through a Machin bound of pi, never a float. The caller marks the result
/// conservative.
///
/// # Panics
/// Only if a binary exponent leaves `i32` (a magnitude beyond `2^(2^31)`), which no `Exact`
/// built from `i16` pi powers and decimal literals reaches.
pub fn round_outward(x: &Exact, prec_bits: u32) -> Interval<Dyadic> {
    let prec = prec_bits.max(1);
    let k = x.pi_pow();
    if k == 0 || x.is_zero() {
        return Interval {
            lo: round_rational(x, prec, false),
            hi: round_rational(x, prec, true),
        };
    }
    let m = u32::from(k.unsigned_abs());
    let w = u64::from(prec) + 64 + u64::from(32 - m.leading_zeros()) * 2;
    let (plo, phi) = pi_bounds(w);
    let (mut lo, mut hi) = (Exact::one(), Exact::one());
    for _ in 0..m {
        lo = mul(&lo, &plo);
        hi = mul(&hi, &phi);
    }
    if k < 0 {
        let one = Exact::one();
        (lo, hi) = (
            one.checked_div(&hi).expect("pi bound > 0"),
            one.checked_div(&lo).expect("pi bound > 0"),
        );
    }
    let r = x.rational();
    let (a, b) = (mul(&r, &lo), mul(&r, &hi));
    let (a, b) = if r.signum() < 0 { (b, a) } else { (a, b) };
    Interval {
        lo: round_rational(&a, prec, false),
        hi: round_rational(&b, prec, true),
    }
}

#[cfg(test)]
mod outward_tests {
    use super::{Exact, Interval};

    fn q(n: i64, d: i64) -> Exact {
        Exact::ratio(n, d).unwrap()
    }

    #[test]
    fn outward_ops_contain_the_exact_result() {
        let a = Interval::new(q(1, 3), q(1, 2)).unwrap();
        let b = Interval::new(q(-1, 5), q(2, 7)).unwrap();
        for w in [4u32, 8, 53] {
            let s = a.add_outward(&b, w);
            assert!(s.lo() <= &q(2, 15) && &q(11, 14) <= s.hi());
            let m = a.mul_outward(&b, w);
            assert!(m.lo() <= &q(-1, 10) && &q(1, 7) <= m.hi());
            let d = a.sub_outward(&b, w);
            assert!(d.lo() <= &q(1, 3).checked_sub(&q(2, 7)).unwrap());
        }
    }

    #[test]
    fn mid_is_the_midpoint() {
        let a = Interval::new(q(1, 3), q(1, 2)).unwrap();
        assert_eq!(a.mid(), q(5, 12));
    }

    #[test]
    fn mag_and_meet() {
        let a = Interval::new(q(1, 3), q(1, 2)).unwrap();
        let b = Interval::new(q(-1, 5), q(2, 7)).unwrap();
        assert_eq!(b.mag(), q(2, 7));
        assert!(
            Interval::sym(&q(1, 2))
                .meet(&Interval::new(q(1, 4), q(1, 1)).unwrap())
                .is_some()
        );
        assert!(a.meet(&Interval::new(q(3, 4), q(1, 1)).unwrap()).is_none());
    }
}

#[cfg(test)]
mod bits_tests {
    use super::{Exact, ceil_bits, floor_bits};

    #[test]
    fn floor_and_ceil_bracket_within_p_bits() {
        let third = Exact::ratio(1, 3).unwrap();
        for p in [1u32, 2, 5, 24, 53, 64] {
            let lo = floor_bits(&third, p);
            let hi = ceil_bits(&third, p);
            assert!(lo.mantissa_bits() <= u64::from(p));
            assert!(hi.mantissa_bits() <= u64::from(p));
            assert!(lo.to_exact() < third && third < hi.to_exact());
        }
    }

    #[test]
    fn floor_and_ceil_known_values() {
        let third = Exact::ratio(1, 3).unwrap();
        // 1/3 at 2 bits: 0.25 (0b0.01) and 0.375 (0b0.011)
        assert_eq!(
            floor_bits(&third, 2).to_exact(),
            Exact::ratio(1, 4).unwrap()
        );
        assert_eq!(ceil_bits(&third, 2).to_exact(), Exact::ratio(3, 8).unwrap());
        // 7 at 2 bits: 6 and 8
        let seven = Exact::from_int(7);
        assert_eq!(floor_bits(&seven, 2).to_exact(), Exact::from_int(6));
        assert_eq!(ceil_bits(&seven, 2).to_exact(), Exact::from_int(8));
        assert_eq!(
            floor_bits(&-seven.clone(), 2).to_exact(),
            Exact::from_int(-8)
        );
        assert_eq!(ceil_bits(&-seven, 2).to_exact(), Exact::from_int(-6));
    }
}
