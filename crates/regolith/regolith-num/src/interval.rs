//! Dyadic rationals, closed intervals, outward rounding, the pi enclosure (lithos 4.2).

use std::cmp::Ordering;
use std::fmt;

use crate::big::{Int, Nat};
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

/// Rational product of positive rational intervals (pi-free values).
fn rmul(a: &Exact, b: &Exact) -> Exact {
    a.checked_mul(b).expect("rational product")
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
        lo = rmul(&lo, &plo);
        hi = rmul(&hi, &phi);
    }
    if k < 0 {
        let one = Exact::one();
        (lo, hi) = (
            one.checked_div(&hi).expect("pi bound > 0"),
            one.checked_div(&lo).expect("pi bound > 0"),
        );
    }
    let r = x.rational();
    let (a, b) = (rmul(&r, &lo), rmul(&r, &hi));
    let (a, b) = if r.signum() < 0 { (b, a) } else { (a, b) };
    Interval {
        lo: round_rational(&a, prec, false),
        hi: round_rational(&b, prec, true),
    }
}
