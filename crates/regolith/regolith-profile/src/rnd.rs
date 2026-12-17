//! Private pi-free rational helpers and `p`-bit dyadic floor and ceiling for the profile members.
//! Interval arithmetic itself is `regolith_num::Interval`.

use regolith_num::{Dyadic, Exact, round_outward};

// frob:accept DUP002 because="checked_op().expect(msg) wrappers; same shape as the band helpers in regolith-uncertain with different messages; moved here unchanged from iv.rs"
pub(crate) fn add(a: &Exact, b: &Exact) -> Exact {
    a.checked_add(b).expect("pi-free sum")
}

pub(crate) fn sub(a: &Exact, b: &Exact) -> Exact {
    a.checked_sub(b).expect("pi-free difference")
}

pub(crate) fn mul(a: &Exact, b: &Exact) -> Exact {
    a.checked_mul(b).expect("pi-free product")
}

pub(crate) fn div(a: &Exact, b: &Exact) -> Exact {
    a.checked_div(b).expect("non-zero pi-free divisor")
}

pub(crate) fn pow2(e: u32) -> Exact {
    Exact::from_int(2)
        .checked_pow_ratio(i32::try_from(e).expect("small exponent"), 1)
        .expect("2^e")
}

// frob:accept DUP004 because="floor_p and ceil_p are the two directions of one rounding; they differ in the bound taken and the ulp sign"
/// The greatest dyadic with at most `p` mantissa bits that is `<= x` (`x` pi-free or not:
/// for a pi power the bound is outward, not correctly rounded).
pub(crate) fn floor_p(x: &Exact, p: u32) -> Dyadic {
    let d = round_outward(x, p).lo().clone();
    if d.mantissa_bits() <= u64::from(p) {
        return d;
    }
    // `round_outward` keeps at most p + 1 bits on a grid at least as fine as the p-bit grid;
    // dropping the odd last bit downward lands on the p-bit floor.
    let step = ulp(&d);
    point(&sub(&d.to_exact(), &step), p)
}

/// The least dyadic with at most `p` mantissa bits that is `>= x`.
pub(crate) fn ceil_p(x: &Exact, p: u32) -> Dyadic {
    let d = round_outward(x, p).hi().clone();
    if d.mantissa_bits() <= u64::from(p) {
        return d;
    }
    let step = ulp(&d);
    point(&add(&d.to_exact(), &step), p)
}

fn ulp(d: &Dyadic) -> Exact {
    let e = d.exponent();
    if e >= 0 {
        pow2(e.unsigned_abs())
    } else {
        div(&Exact::one(), &pow2(e.unsigned_abs()))
    }
}

/// A dyadic that fits `p` bits, as a `Dyadic`.
fn point(x: &Exact, p: u32) -> Dyadic {
    let r = round_outward(x, p);
    debug_assert!(r.lo() == r.hi(), "value fits p bits");
    r.lo().clone()
}

#[cfg(test)]
mod tests {
    use super::{Exact, ceil_p, floor_p};

    #[test]
    fn floor_and_ceil_bracket_within_p_bits() {
        let third = Exact::ratio(1, 3).unwrap();
        for p in [1u32, 2, 5, 24, 53, 64] {
            let lo = floor_p(&third, p);
            let hi = ceil_p(&third, p);
            assert!(lo.mantissa_bits() <= u64::from(p));
            assert!(hi.mantissa_bits() <= u64::from(p));
            assert!(lo.to_exact() < third && third < hi.to_exact());
        }
    }

    #[test]
    fn floor_and_ceil_known_values() {
        let third = Exact::ratio(1, 3).unwrap();
        // 1/3 at 2 bits: 0.25 (0b0.01) and 0.375 (0b0.011)
        assert_eq!(floor_p(&third, 2).to_exact(), Exact::ratio(1, 4).unwrap());
        assert_eq!(ceil_p(&third, 2).to_exact(), Exact::ratio(3, 8).unwrap());
        // 7 at 2 bits: 6 and 8
        let seven = Exact::from_int(7);
        assert_eq!(floor_p(&seven, 2).to_exact(), Exact::from_int(6));
        assert_eq!(ceil_p(&seven, 2).to_exact(), Exact::from_int(8));
        assert_eq!(floor_p(&-seven.clone(), 2).to_exact(), Exact::from_int(-8));
        assert_eq!(ceil_p(&-seven, 2).to_exact(), Exact::from_int(-6));
    }
}
