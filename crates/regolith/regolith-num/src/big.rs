//! Private arbitrary-precision integers: little-endian `u32` limbs, pure Rust, no unsafe.
//!
//! Results are a function of the values alone (limb width never shows, lithos 4.2). Division is
//! binary shift-subtract and gcd is binary (Stein): simple and exact, fast enough for kernel sizes.

use std::cmp::Ordering;

/// Natural number; `0` is the empty limb vector; no trailing zero limb.
#[derive(Clone, PartialEq, Eq, Hash, Default, Debug)]
pub(crate) struct Nat(Vec<u32>);

impl Nat {
    pub(crate) fn zero() -> Nat {
        Nat(Vec::new())
    }

    pub(crate) fn from_u64(v: u64) -> Nat {
        #[allow(clippy::cast_possible_truncation)]
        let mut n = Nat(vec![v as u32, (v >> 32) as u32]);
        n.trim();
        n
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn is_one(&self) -> bool {
        self.0 == [1]
    }

    pub(crate) fn bit_len(&self) -> u64 {
        match self.0.last() {
            None => 0,
            Some(&top) => (self.0.len() as u64 - 1) * 32 + u64::from(32 - top.leading_zeros()),
        }
    }

    fn bit(&self, i: u64) -> bool {
        let limb = usize::try_from(i / 32).unwrap_or(usize::MAX);
        self.0.get(limb).is_some_and(|l| (l >> (i % 32)) & 1 == 1)
    }

    pub(crate) fn trailing_zeros(&self) -> u64 {
        let mut z = 0;
        for &l in &self.0 {
            if l == 0 {
                z += 32;
            } else {
                return z + u64::from(l.trailing_zeros());
            }
        }
        z
    }

    pub(crate) fn add(&self, o: &Nat) -> Nat {
        let (a, b) = if self.0.len() >= o.0.len() {
            (self, o)
        } else {
            (o, self)
        };
        let mut out = Vec::with_capacity(a.0.len() + 1);
        let mut carry = 0u64;
        for i in 0..a.0.len() {
            let s = u64::from(a.0[i]) + u64::from(b.0.get(i).copied().unwrap_or(0)) + carry;
            #[allow(clippy::cast_possible_truncation)]
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry > 0 {
            #[allow(clippy::cast_possible_truncation)]
            out.push(carry as u32);
        }
        Nat(out)
    }

    /// `self - o`; requires `self >= o`.
    pub(crate) fn sub(&self, o: &Nat) -> Nat {
        debug_assert!(*self >= *o);
        let mut out = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for i in 0..self.0.len() {
            let mut d = i64::from(self.0[i]) - i64::from(o.0.get(i).copied().unwrap_or(0)) - borrow;
            borrow = 0;
            if d < 0 {
                d += 1 << 32;
                borrow = 1;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            out.push(d as u32);
        }
        let mut n = Nat(out);
        n.trim();
        n
    }

    pub(crate) fn mul(&self, o: &Nat) -> Nat {
        if self.is_zero() || o.is_zero() {
            return Nat::zero();
        }
        let mut out = vec![0u32; self.0.len() + o.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in o.0.iter().enumerate() {
                let t = u64::from(a) * u64::from(b) + u64::from(out[i + j]) + carry;
                #[allow(clippy::cast_possible_truncation)]
                {
                    out[i + j] = t as u32;
                }
                carry = t >> 32;
            }
            let mut k = i + o.0.len();
            while carry > 0 {
                let t = u64::from(out[k]) + carry;
                #[allow(clippy::cast_possible_truncation)]
                {
                    out[k] = t as u32;
                }
                carry = t >> 32;
                k += 1;
            }
        }
        let mut n = Nat(out);
        n.trim();
        n
    }

    pub(crate) fn mul_small(&self, m: u32) -> Nat {
        self.mul(&Nat::from_u64(u64::from(m)))
    }

    pub(crate) fn shl(&self, bits: u64) -> Nat {
        if self.is_zero() {
            return Nat::zero();
        }
        let limbs = usize::try_from(bits / 32).expect("shift fits usize");
        let r = bits % 32;
        let mut out = vec![0u32; limbs];
        let mut carry = 0u32;
        for &l in &self.0 {
            if r == 0 {
                out.push(l);
            } else {
                out.push((l << r) | carry);
                carry = l >> (32 - r);
            }
        }
        if carry > 0 {
            out.push(carry);
        }
        Nat(out)
    }

    pub(crate) fn shr(&self, bits: u64) -> Nat {
        let limbs = usize::try_from(bits / 32).unwrap_or(usize::MAX);
        if limbs >= self.0.len() {
            return Nat::zero();
        }
        let r = bits % 32;
        let src = &self.0[limbs..];
        let mut out = Vec::with_capacity(src.len());
        for i in 0..src.len() {
            if r == 0 {
                out.push(src[i]);
            } else {
                let hi = src.get(i + 1).copied().unwrap_or(0);
                out.push((src[i] >> r) | (hi << (32 - r)));
            }
        }
        let mut n = Nat(out);
        n.trim();
        n
    }

    /// `(self / d, self % d)`; `d` must be non-zero.
    pub(crate) fn divrem(&self, d: &Nat) -> (Nat, Nat) {
        assert!(!d.is_zero(), "division by zero");
        if self < d {
            return (Nat::zero(), self.clone());
        }
        if d.0.len() == 1 {
            let (q, r) = self.divrem_small(d.0[0]);
            return (q, Nat::from_u64(u64::from(r)));
        }
        let mut q = Nat::zero();
        let mut r = Nat::zero();
        let mut i = self.bit_len();
        while i > 0 {
            i -= 1;
            r = r.shl(1);
            if self.bit(i) {
                r = r.add(&Nat::from_u64(1));
            }
            if r >= *d {
                r = r.sub(d);
                q = q.add(&Nat::from_u64(1).shl(i));
            }
        }
        (q, r)
    }

    pub(crate) fn divrem_small(&self, d: u32) -> (Nat, u32) {
        assert!(d != 0, "division by zero");
        let mut out = vec![0u32; self.0.len()];
        let mut rem = 0u64;
        for i in (0..self.0.len()).rev() {
            let cur = (rem << 32) | u64::from(self.0[i]);
            #[allow(clippy::cast_possible_truncation)]
            {
                out[i] = (cur / u64::from(d)) as u32;
            }
            rem = cur % u64::from(d);
        }
        let mut n = Nat(out);
        n.trim();
        #[allow(clippy::cast_possible_truncation)]
        (n, rem as u32)
    }

    pub(crate) fn gcd(&self, o: &Nat) -> Nat {
        if self.is_zero() {
            return o.clone();
        }
        if o.is_zero() {
            return self.clone();
        }
        let shift = self.trailing_zeros().min(o.trailing_zeros());
        let mut a = self.shr(self.trailing_zeros());
        let mut b = o.clone();
        loop {
            b = b.shr(b.trailing_zeros());
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            b = b.sub(&a);
            if b.is_zero() {
                return a.shl(shift);
            }
        }
    }

    pub(crate) fn pow(&self, mut e: u32) -> Nat {
        let mut base = self.clone();
        let mut acc = Nat::from_u64(1);
        while e > 0 {
            if e & 1 == 1 {
                acc = acc.mul(&base);
            }
            e >>= 1;
            if e > 0 {
                base = base.mul(&base);
            }
        }
        acc
    }

    /// The exact `n`-th root, or `None` when `self` is not a perfect `n`-th power.
    pub(crate) fn exact_root(&self, n: u32) -> Option<Nat> {
        if n == 1 || self.is_zero() || self.is_one() {
            return Some(self.clone());
        }
        // Binary search over [0, 2^(ceil(bits/n))].
        let mut lo = Nat::zero();
        let mut hi = Nat::from_u64(1).shl(self.bit_len().div_ceil(u64::from(n)));
        while lo < hi {
            let mid = lo.add(&hi).add(&Nat::from_u64(1)).shr(1);
            if mid.pow(n) <= *self {
                lo = mid;
            } else {
                hi = mid.sub(&Nat::from_u64(1));
            }
        }
        (lo.pow(n) == *self).then_some(lo)
    }

    pub(crate) fn to_decimal(&self) -> String {
        if self.is_zero() {
            return "0".to_owned();
        }
        let mut chunks = Vec::new();
        let mut n = self.clone();
        while !n.is_zero() {
            let (q, r) = n.divrem_small(1_000_000_000);
            chunks.push(r);
            n = q;
        }
        let mut s = chunks.pop().map(|c| c.to_string()).unwrap_or_default();
        for c in chunks.iter().rev() {
            let t = c.to_string();
            s.extend(std::iter::repeat_n('0', 9 - t.len()));
            s.push_str(&t);
        }
        s
    }

    /// Parse ASCII digits (the caller has validated them).
    pub(crate) fn from_digits(digits: &[u8]) -> Nat {
        let mut n = Nat::zero();
        for chunk in digits.chunks(9) {
            let mut v = 0u32;
            let mut mul = 1u32;
            for &c in chunk {
                v = v * 10 + u32::from(c - b'0');
                mul *= 10;
            }
            n = n.mul_small(mul).add(&Nat::from_u64(u64::from(v)));
        }
        n
    }
}

impl Ord for Nat {
    fn cmp(&self, o: &Nat) -> Ordering {
        self.0
            .len()
            .cmp(&o.0.len())
            .then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }
}

impl PartialOrd for Nat {
    fn partial_cmp(&self, o: &Nat) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Signed integer: sign and magnitude; zero is never negative.
#[derive(Clone, PartialEq, Eq, Hash, Default, Debug)]
pub(crate) struct Int {
    neg: bool,
    mag: Nat,
}

impl Int {
    pub(crate) fn new(neg: bool, mag: Nat) -> Int {
        Int {
            neg: neg && !mag.is_zero(),
            mag,
        }
    }

    pub(crate) fn from_i64(v: i64) -> Int {
        Int::new(v < 0, Nat::from_u64(v.unsigned_abs()))
    }

    pub(crate) fn is_neg(&self) -> bool {
        self.neg
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }

    pub(crate) fn mag(&self) -> &Nat {
        &self.mag
    }

    pub(crate) fn neg(&self) -> Int {
        Int::new(!self.neg, self.mag.clone())
    }

    pub(crate) fn add(&self, o: &Int) -> Int {
        if self.neg == o.neg {
            return Int::new(self.neg, self.mag.add(&o.mag));
        }
        if self.mag >= o.mag {
            Int::new(self.neg, self.mag.sub(&o.mag))
        } else {
            Int::new(o.neg, o.mag.sub(&self.mag))
        }
    }

    pub(crate) fn sub(&self, o: &Int) -> Int {
        self.add(&o.neg())
    }

    pub(crate) fn mul(&self, o: &Int) -> Int {
        Int::new(self.neg != o.neg, self.mag.mul(&o.mag))
    }

    pub(crate) fn mul_nat(&self, o: &Nat) -> Int {
        Int::new(self.neg, self.mag.mul(o))
    }

    /// Floor division by a positive natural.
    pub(crate) fn div_floor(&self, d: &Nat) -> Int {
        let (q, r) = self.mag.divrem(d);
        if self.neg && !r.is_zero() {
            Int::new(true, q.add(&Nat::from_u64(1)))
        } else {
            Int::new(self.neg, q)
        }
    }

    /// Ceiling division by a positive natural.
    pub(crate) fn div_ceil(&self, d: &Nat) -> Int {
        self.neg().div_floor(d).neg()
    }
}

impl Ord for Int {
    fn cmp(&self, o: &Int) -> Ordering {
        match (self.neg, o.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.mag.cmp(&o.mag),
            (true, true) => o.mag.cmp(&self.mag),
        }
    }
}

impl PartialOrd for Int {
    fn partial_cmp(&self, o: &Int) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Nat {
        Nat::from_digits(s.as_bytes())
    }

    #[test]
    fn decimal_round_trip_and_ops() {
        let a = n("123456789012345678901234567890");
        assert_eq!(a.to_decimal(), "123456789012345678901234567890");
        let b = n("987654321987654321");
        let p = a.mul(&b);
        let (q, r) = p.add(&n("5")).divrem(&b);
        assert_eq!(q, a);
        assert_eq!(r, n("5"));
        assert_eq!(n("48").gcd(&n("180")), n("12"));
        assert_eq!(n("1000000").exact_root(3), Some(n("100")));
        assert_eq!(n("1000").exact_root(2), None);
        assert_eq!(a.shl(77).shr(77), a);
        assert_eq!(n("1").shl(64).bit_len(), 65);
        assert_eq!(Int::from_i64(-7).div_floor(&n("2")), Int::from_i64(-4));
        assert_eq!(Int::from_i64(-7).div_ceil(&n("2")), Int::from_i64(-3));
        assert_eq!(Int::from_i64(7).div_ceil(&n("2")), Int::from_i64(4));
    }
}
