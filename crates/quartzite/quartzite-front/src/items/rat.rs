//! Exact rationals over `i128` for body numbers (D16 to D20): every operation is checked, and an
//! overflow is `None`, never a wrap.

use std::cmp::Ordering;

/// A rational in lowest terms with a positive denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rat {
    pub(crate) n: i128,
    pub(crate) d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    i128::try_from(a).unwrap_or(1)
}

impl Rat {
    pub(crate) const ZERO: Rat = Rat { n: 0, d: 1 };
    pub(crate) const ONE: Rat = Rat { n: 1, d: 1 };

    pub(crate) fn int(n: i128) -> Rat {
        Rat { n, d: 1 }
    }

    pub(crate) fn new(n: i128, d: i128) -> Option<Rat> {
        if d == 0 {
            return None;
        }
        let g = gcd(n, d).max(1);
        let (n, d) = (n / g, d / g);
        if d < 0 {
            Some(Rat {
                n: n.checked_neg()?,
                d: d.checked_neg()?,
            })
        } else {
            Some(Rat { n, d })
        }
    }

    /// `2^e` for a signed exponent.
    pub(crate) fn pow2(e: i32) -> Option<Rat> {
        let m = 1i128.checked_shl(e.unsigned_abs())?;
        if e >= 0 {
            Rat::new(m, 1)
        } else {
            Rat::new(1, m)
        }
    }

    #[allow(clippy::many_single_char_names)]
    pub(crate) fn add(self, o: Rat) -> Option<Rat> {
        let g = gcd(self.d, o.d).max(1);
        let l = (self.d / g).checked_mul(o.d)?;
        let a = self.n.checked_mul(l / self.d)?;
        let b = o.n.checked_mul(l / o.d)?;
        Rat::new(a.checked_add(b)?, l)
    }

    pub(crate) fn neg(self) -> Rat {
        Rat {
            n: -self.n,
            d: self.d,
        }
    }

    pub(crate) fn minus(self, o: Rat) -> Option<Rat> {
        self.add(o.neg())
    }

    pub(crate) fn mul(self, o: Rat) -> Option<Rat> {
        let g1 = gcd(self.n, o.d).max(1);
        let g2 = gcd(o.n, self.d).max(1);
        Rat::new(
            (self.n / g1).checked_mul(o.n / g2)?,
            (self.d / g2).checked_mul(o.d / g1)?,
        )
    }

    pub(crate) fn div(self, o: Rat) -> Option<Rat> {
        if o.n == 0 {
            return None;
        }
        self.mul(Rat::new(o.d, o.n)?)
    }

    pub(crate) fn abs(self) -> Rat {
        Rat {
            n: self.n.abs(),
            d: self.d,
        }
    }

    pub(crate) fn is_zero(self) -> bool {
        self.n == 0
    }

    pub(crate) fn is_int(self) -> bool {
        self.d == 1
    }

    /// `floor(self)`.
    pub(crate) fn floor(self) -> i128 {
        self.n.div_euclid(self.d)
    }

    pub(crate) fn cmp(self, o: Rat) -> Ordering {
        match (self.n.checked_mul(o.d), o.n.checked_mul(self.d)) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => self
                .floor()
                .cmp(&o.floor())
                .then_with(|| (self.n.signum()).cmp(&o.n.signum())),
        }
    }

    pub(crate) fn max(self, o: Rat) -> Rat {
        if self.cmp(o) == Ordering::Less {
            o
        } else {
            self
        }
    }
}

/// `floor(sqrt(v))` for `v >= 0`.
pub(crate) fn isqrt(v: i128) -> i128 {
    if v < 2 {
        return v.max(0);
    }
    let mut x = 1i128 << (i128::BITS - v.leading_zeros()).div_ceil(2);
    loop {
        let y = i128::midpoint(x, v / x);
        if y >= x {
            return x;
        }
        x = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowest_terms_and_sign() {
        let r = Rat::new(6, -4).unwrap();
        assert_eq!((r.n, r.d), (-3, 2));
    }

    #[test]
    fn a_sum_is_in_lowest_terms() {
        let s = Rat::new(1, 3)
            .unwrap()
            .add(Rat::new(1, 6).unwrap())
            .unwrap();
        assert_eq!((s.n, s.d), (1, 2));
    }

    #[test]
    fn isqrt_is_floor() {
        for v in 0..2000i128 {
            let r = isqrt(v);
            assert!(r * r <= v && (r + 1) * (r + 1) > v, "{v}");
        }
        assert_eq!(isqrt(1i128 << 100), 1i128 << 50);
    }
}
