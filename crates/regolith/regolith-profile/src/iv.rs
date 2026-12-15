//! Private outward interval arithmetic over pi-free rationals, rounded to a working precision
//! after every operation (lithos 4.7: a member rounds outward after every `+`, `-`, `*`, `/`).

use regolith_num::{Dyadic, Exact, round_outward};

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

pub(crate) fn abs(a: &Exact) -> Exact {
    if a.signum() < 0 {
        -a.clone()
    } else {
        a.clone()
    }
}

pub(crate) fn pow2(e: u32) -> Exact {
    Exact::from_int(2)
        .checked_pow_ratio(i32::try_from(e).expect("small exponent"), 1)
        .expect("2^e")
}

/// The greatest dyadic with at most `p` mantissa bits that is `<= x` (`x` pi-free or not:
/// for a pi power the bound is outward, not correctly rounded).
pub(crate) fn floor_p(x: &Exact, p: u32) -> Dyadic {
    let d = round_outward(x, p).lo().clone();
    if d.mantissa_bits() <= u64::from(p) {
        return d;
    }
    // `round_outward` keeps at most p + 1 bits on a grid at least as fine as the p-bit grid;
    // dropping the odd last bit downward lands on the p-bit floor.
    step_from(&d, p, false)
}

/// The least dyadic with at most `p` mantissa bits that is `>= x`.
pub(crate) fn ceil_p(x: &Exact, p: u32) -> Dyadic {
    let d = round_outward(x, p).hi().clone();
    if d.mantissa_bits() <= u64::from(p) {
        return d;
    }
    step_from(&d, p, true)
}

/// `d` moved one ulp up (`up`) or down, as a `p`-bit dyadic.
fn step_from(d: &Dyadic, p: u32, up: bool) -> Dyadic {
    let step = ulp(d);
    let moved = if up {
        add(&d.to_exact(), &step)
    } else {
        sub(&d.to_exact(), &step)
    };
    point(&moved, p)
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

/// A closed interval `lo..=hi` of pi-free rationals.
#[derive(Clone, Debug)]
pub(crate) struct Iv {
    pub(crate) lo: Exact,
    pub(crate) hi: Exact,
}

impl Iv {
    pub(crate) fn point(x: Exact) -> Iv {
        Iv {
            lo: x.clone(),
            hi: x,
        }
    }

    /// An enclosure of any `Exact`: the point when pi-free, else the outward pi bound.
    pub(crate) fn of(x: &Exact, w: u32) -> Iv {
        if x.pi_pow() == 0 {
            Iv::point(x.clone())
        } else {
            let r = round_outward(x, w);
            Iv {
                lo: r.lo().to_exact(),
                hi: r.hi().to_exact(),
            }
        }
    }

    fn rounded(lo: &Exact, hi: &Exact, w: u32) -> Iv {
        Iv {
            lo: round_outward(lo, w).lo().to_exact(),
            hi: round_outward(hi, w).hi().to_exact(),
        }
    }

    pub(crate) fn sym(r: &Exact) -> Iv {
        Iv {
            lo: -r.clone(),
            hi: r.clone(),
        }
    }

    pub(crate) fn add(&self, o: &Iv, w: u32) -> Iv {
        Iv::rounded(&add(&self.lo, &o.lo), &add(&self.hi, &o.hi), w)
    }

    pub(crate) fn sub(&self, o: &Iv, w: u32) -> Iv {
        Iv::rounded(&sub(&self.lo, &o.hi), &sub(&self.hi, &o.lo), w)
    }

    pub(crate) fn mul(&self, o: &Iv, w: u32) -> Iv {
        let c = [
            mul(&self.lo, &o.lo),
            mul(&self.lo, &o.hi),
            mul(&self.hi, &o.lo),
            mul(&self.hi, &o.hi),
        ];
        let lo = c.iter().min().expect("four products");
        let hi = c.iter().max().expect("four products");
        Iv::rounded(lo, hi, w)
    }

    /// `self * k` for an exact pi-free `k`.
    pub(crate) fn scale(&self, k: &Exact, w: u32) -> Iv {
        let (a, b) = (mul(&self.lo, k), mul(&self.hi, k));
        if k.signum() < 0 {
            Iv::rounded(&b, &a, w)
        } else {
            Iv::rounded(&a, &b, w)
        }
    }

    /// `max(|lo|, |hi|)`.
    pub(crate) fn mag(&self) -> Exact {
        abs(&self.lo).max(abs(&self.hi))
    }

    pub(crate) fn mid(&self) -> Exact {
        div(&add(&self.lo, &self.hi), &Exact::from_int(2))
    }

    /// The intersection; `None` when empty.
    pub(crate) fn meet(&self, o: &Iv) -> Option<Iv> {
        let lo = self.lo.clone().max(o.lo.clone());
        let hi = self.hi.clone().min(o.hi.clone());
        (lo <= hi).then_some(Iv { lo, hi })
    }
}

#[cfg(test)]
mod tests {
    use super::{Exact, ceil_p, floor_p};

    #[test]
    fn floor_and_ceil_at_p_bits() {
        let third = Exact::ratio(1, 3).unwrap();
        for p in [1u32, 2, 5, 24, 53, 64] {
            let lo = floor_p(&third, p);
            let hi = ceil_p(&third, p);
            assert!(lo.mantissa_bits() <= u64::from(p));
            assert!(hi.mantissa_bits() <= u64::from(p));
            assert!(lo.to_exact() < third && third < hi.to_exact());
        }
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
