//! `Ratio`: the exact non-negative rational the generated units are computed in. `lower` reads each
//! `Exact` of the front end into one (its canonical text, CANON K8), so this module and its tests need
//! no numeric crate.

use std::cmp::Ordering;

/// An exact non-negative rational `num / den`, `den > 0`, in lowest terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    num: u128,
    den: u128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Ratio {
    /// `num / den`; `None` when `den` is zero.
    #[must_use]
    pub fn new(num: u128, den: u128) -> Option<Ratio> {
        if den == 0 {
            return None;
        }
        let g = gcd(num, den).max(1);
        Some(Ratio {
            num: num / g,
            den: den / g,
        })
    }

    /// The integer `n`.
    #[must_use]
    pub fn int(n: u128) -> Ratio {
        Ratio { num: n, den: 1 }
    }

    /// Read the canonical text of an `Exact` (CANON K8): `123`, `0.25`, `1/3`. `None` for a
    /// negative value, a pi power or any other spelling.
    #[must_use]
    pub fn from_canonical(s: &str) -> Option<Ratio> {
        if s.starts_with('-') || s.contains("pi") {
            return None;
        }
        if let Some((n, d)) = s.split_once('/') {
            return Ratio::new(n.parse().ok()?, d.parse().ok()?);
        }
        match s.split_once('.') {
            None => Some(Ratio::int(s.parse().ok()?)),
            Some((i, f)) => {
                let places = u32::try_from(f.len()).ok()?;
                let den = 10u128.checked_pow(places)?;
                let num = i
                    .parse::<u128>()
                    .ok()?
                    .checked_mul(den)?
                    .checked_add(f.parse().ok()?)?;
                Ratio::new(num, den)
            }
        }
    }

    /// `self * o`; `None` on overflow.
    #[must_use]
    pub fn times(self, o: Ratio) -> Option<Ratio> {
        let g1 = gcd(self.num, o.den).max(1);
        let g2 = gcd(o.num, self.den).max(1);
        Ratio::new(
            (self.num / g1).checked_mul(o.num / g2)?,
            (self.den / g2).checked_mul(o.den / g1)?,
        )
    }

    /// `self / o`; `None` on overflow or a zero divisor.
    #[must_use]
    pub fn over(self, o: Ratio) -> Option<Ratio> {
        if o.num == 0 {
            return None;
        }
        self.times(Ratio {
            num: o.den,
            den: o.num,
        })
    }

    /// `self + o`; `None` on overflow.
    #[must_use]
    pub fn plus(self, o: Ratio) -> Option<Ratio> {
        let g = gcd(self.den, o.den).max(1);
        let den = (self.den / g).checked_mul(o.den)?;
        let num = self
            .num
            .checked_mul(o.den / g)?
            .checked_add(o.num.checked_mul(self.den / g)?)?;
        Ratio::new(num, den)
    }

    /// The integer value, when `self` is one.
    #[must_use]
    pub fn as_int(self) -> Option<u128> {
        (self.den == 1).then_some(self.num)
    }

    /// The least integer not below `self`.
    #[must_use]
    pub fn ceil(self) -> u128 {
        self.num.div_ceil(self.den)
    }
}

impl Ord for Ratio {
    #[allow(clippy::many_single_char_names)] // a/b against c/d
    fn cmp(&self, o: &Ratio) -> Ordering {
        // Both sides fit u128 * u128 only as u256; compare by continued division instead.
        let (mut a, mut b, mut c, mut d) = (self.num, self.den, o.num, o.den);
        let mut flip = false;
        loop {
            let (qa, ra) = (a / b, a % b);
            let (qc, rc) = (c / d, c % d);
            if qa != qc {
                let r = qa.cmp(&qc);
                return if flip { r.reverse() } else { r };
            }
            match (ra == 0, rc == 0) {
                (true, true) => return Ordering::Equal,
                (true, false) => {
                    return if flip {
                        Ordering::Greater
                    } else {
                        Ordering::Less
                    };
                }
                (false, true) => {
                    return if flip {
                        Ordering::Less
                    } else {
                        Ordering::Greater
                    };
                }
                (false, false) => {
                    // a/b = qa + ra/b; compare ra/b with rc/d, i.e. d/rc with b/ra, reversed.
                    (a, b, c, d) = (b, ra, d, rc);
                    flip = !flip;
                }
            }
        }
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, o: &Ratio) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[cfg(test)]
mod tests {
    use super::Ratio;

    #[test]
    fn canonical_text_reads_to_the_rational_it_names() {
        assert_eq!(Ratio::from_canonical("0.25"), Ratio::new(1, 4));
        assert_eq!(
            Ratio::from_canonical("170000000"),
            Some(Ratio::int(170_000_000))
        );
        assert_eq!(Ratio::from_canonical("1/3"), Ratio::new(1, 3));
        assert_eq!(Ratio::from_canonical("0.00002"), Ratio::new(1, 50_000));
        assert_eq!(Ratio::from_canonical("-1"), None);
        assert_eq!(Ratio::from_canonical("2*pi^1"), None);
    }

    #[test]
    fn arithmetic_and_order_are_exact() {
        let a = Ratio::new(1, 3).unwrap();
        let b = Ratio::new(1, 4).unwrap();
        assert_eq!(a.plus(b), Ratio::new(7, 12));
        assert_eq!(a.times(b), Ratio::new(1, 12));
        assert_eq!(a.over(b), Ratio::new(4, 3));
        assert!(a > b);
        assert!(b < a);
        assert_eq!(Ratio::new(2, 6).unwrap().cmp(&a), std::cmp::Ordering::Equal);
        assert!(Ratio::new(5, 2).unwrap() > Ratio::int(2));
        assert!(Ratio::int(2) < Ratio::new(5, 2).unwrap());
        assert!(Ratio::new(7, 3).unwrap() < Ratio::new(5, 2).unwrap());
        assert_eq!(Ratio::new(7, 3).unwrap().ceil(), 3);
        assert_eq!(Ratio::int(3).ceil(), 3);
    }
}
