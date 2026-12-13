//! Interval bisection on a monotone residual (lithos 4.7; `op_point_split`, `colebrook_split`).

use regolith_num::{Exact, Interval};

use crate::ProfileError;

/// A residual: maps an interval argument to an outward enclosure of the residual over it.
pub type IntervalFn = dyn Fn(&Interval<Exact>) -> Interval<Exact>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sign {
    Neg,
    Pos,
    Zero,
    Straddle,
}

fn sign(f: &IntervalFn, x: &Exact) -> Sign {
    let r = f(&Interval::point(x.clone()));
    if r.hi().signum() < 0 {
        Sign::Neg
    } else if r.lo().signum() > 0 {
        Sign::Pos
    } else if r.lo().is_zero() && r.hi().is_zero() {
        Sign::Zero
    } else {
        Sign::Straddle
    }
}

fn flip(s: Sign) -> Sign {
    match s {
        Sign::Neg => Sign::Pos,
        Sign::Pos => Sign::Neg,
        o => o,
    }
}

/// Bisect `x = a..=b` for the root of a monotone residual `f`, at most `steps` halvings.
///
/// The side of each end is the strict sign of `f` at it (a straddling end takes the opposite
/// of the other end; both straddling: `x` is returned unchanged). Each step evaluates `f` at
/// the exact midpoint `m`: a strict sign of an end's side moves that end to `m`; an exact zero
/// returns the point `m`; an enclosure that straddles zero stops and returns the current
/// bracket. The output is one exact interval, the same on every host.
///
/// # Errors
/// `ProfileError::NotBracketed` when both ends have the same strict sign;
/// `ProfileError::MixedPiPowers` when the ends carry different pi powers.
///
/// # Panics
/// Never: the bracket keeps `a <= b`.
pub fn bisect_monotone(
    f: &IntervalFn,
    x: Interval<Exact>,
    steps: u32,
) -> Result<Interval<Exact>, ProfileError> {
    let (mut a, mut b) = (x.lo().clone(), x.hi().clone());
    if a.checked_add(&b).is_err() {
        return Err(ProfileError::MixedPiPowers);
    }
    let (sa, sb) = (sign(f, &a), sign(f, &b));
    if sa == Sign::Zero {
        return Ok(Interval::point(a));
    }
    if sb == Sign::Zero {
        return Ok(Interval::point(b));
    }
    let (side_a, side_b) = match (sa, sb) {
        (Sign::Straddle, Sign::Straddle) => return Ok(x),
        (Sign::Straddle, s) => (flip(s), s),
        (s, Sign::Straddle) => (s, flip(s)),
        (s, t) if s == t => return Err(ProfileError::NotBracketed),
        (s, t) => (s, t),
    };
    let two = Exact::from_int(2);
    for _ in 0..steps {
        let m = a
            .checked_add(&b)
            .and_then(|s| s.checked_div(&two))
            .map_err(|_| ProfileError::MixedPiPowers)?;
        match sign(f, &m) {
            Sign::Zero => return Ok(Interval::point(m)),
            s if s == side_a => a = m,
            s if s == side_b => b = m,
            _ => break,
        }
    }
    Ok(Interval::new(a, b).expect("a <= b is kept"))
}
