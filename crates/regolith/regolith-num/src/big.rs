//! Private arbitrary-precision integers: little-endian `u32` limbs, pure Rust, no unsafe.
//!
//! Results are a function of the values alone (limb width never shows, lithos 4.2). Division is
//! limb-based long division (Knuth Algorithm D) and gcd is binary (Stein); both exact.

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

    #[cfg(test)]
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
        self.divrem_knuth(d)
    }

    /// Limb-based long division (Knuth TAOCP vol 2, 4.3.1, Algorithm D); `d` has >= 2 limbs and
    /// `self >= d`.
    fn divrem_knuth(&self, d: &Nat) -> (Nat, Nat) {
        const B: u64 = 1 << 32;
        // D1: normalise so the top divisor limb has its high bit set.
        let s = d.0[d.0.len() - 1].leading_zeros();
        let v = d.shl(u64::from(s)).0;
        let mut u = self.shl(u64::from(s)).0;
        let n = v.len();
        if u.len() == self.0.len() {
            u.push(0);
        }
        let m = u.len() - n - 1;
        let mut q = vec![0u32; m + 1];
        let vtop = u64::from(v[n - 1]);
        let vnext = u64::from(v[n - 2]);
        for j in (0..=m).rev() {
            // D3: estimate qhat from the top two limbs, correct with the third.
            let num = (u64::from(u[j + n]) << 32) | u64::from(u[j + n - 1]);
            let mut qhat = num / vtop;
            let mut rhat = num % vtop;
            while qhat >= B || qhat * vnext > ((rhat << 32) | u64::from(u[j + n - 2])) {
                qhat -= 1;
                rhat += vtop;
                if rhat >= B {
                    break;
                }
            }
            // D4: multiply and subtract.
            let mut borrow = 0i64;
            let mut carry = 0u64;
            for i in 0..n {
                let p = qhat * u64::from(v[i]) + carry;
                carry = p >> 32;
                #[allow(clippy::cast_possible_wrap)]
                let t = i64::from(u[i + j]) - borrow - (p & 0xffff_ffff) as i64;
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    u[i + j] = t as u32;
                }
                borrow = i64::from(t < 0);
            }
            #[allow(clippy::cast_possible_wrap)]
            let t = i64::from(u[j + n]) - borrow - carry as i64;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            {
                u[j + n] = t as u32;
            }
            // D5/D6: qhat was one too large at most; add back.
            if t < 0 {
                qhat -= 1;
                let mut c = 0u64;
                for i in 0..n {
                    let s2 = u64::from(u[i + j]) + u64::from(v[i]) + c;
                    #[allow(clippy::cast_possible_truncation)]
                    {
                        u[i + j] = s2 as u32;
                    }
                    c = s2 >> 32;
                }
                #[allow(clippy::cast_possible_truncation)]
                {
                    u[j + n] = u[j + n].wrapping_add(c as u32);
                }
            }
            #[allow(clippy::cast_possible_truncation)]
            {
                q[j] = qhat as u32;
            }
        }
        // D8: unnormalise the remainder.
        u.truncate(n);
        let mut r = Nat(u);
        r.trim();
        let r = r.shr(u64::from(s));
        let mut q = Nat(q);
        q.trim();
        (q, r)
    }

    /// The original bit-serial shift-subtract division, kept as the differential-test oracle.
    #[cfg(test)]
    fn divrem_bitserial(&self, d: &Nat) -> (Nat, Nat) {
        assert!(!d.is_zero(), "division by zero");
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

    /// Deterministic xorshift64* so the property test needs no dev-dependency.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
        }

        /// A limb biased toward the edge values that trip qhat estimation and add-back.
        #[allow(clippy::cast_possible_truncation)]
        fn limb(&mut self) -> u32 {
            match self.next() % 8 {
                0 => 0,
                1 => u32::MAX,
                2 => 0x8000_0000,
                3 => 0x7fff_ffff,
                4 => 1,
                _ => self.next() as u32,
            }
        }

        fn nat(&mut self, max_limbs: u64) -> Nat {
            let len = usize::try_from(self.next() % (max_limbs + 1)).expect("small");
            let mut v: Vec<u32> = (0..len).map(|_| self.limb()).collect();
            if self.next().is_multiple_of(4)
                && let Some(top) = v.last_mut()
            {
                *top >>= self.next() % 32;
            }
            let mut out = Nat(v);
            out.trim();
            out
        }
    }

    fn check_div(a: &Nat, d: &Nat) {
        let fast = a.divrem(d);
        let slow = a.divrem_bitserial(d);
        assert_eq!(fast, slow, "divrem mismatch for {a:?} / {d:?}");
        assert!(fast.1 < *d);
        assert_eq!(fast.0.mul(d).add(&fast.1), *a);
    }

    #[test]
    fn divrem_matches_bitserial_oracle() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for _ in 0..4_000 {
            let a = rng.nat(10);
            let d = rng.nat(6);
            if d.is_zero() {
                continue;
            }
            check_div(&a, &d);
            // Products plus a small offset exercise exact and near-exact quotients.
            let q = rng.nat(5);
            check_div(&q.mul(&d), &d);
            if !d.is_one() {
                check_div(&q.mul(&d).add(&d.sub(&Nat::from_u64(1))), &d);
            }
        }
    }

    #[test]
    fn divrem_add_back_cases() {
        // Classic Algorithm D step D6 triggers (Hacker's Delight divmnu tests, 32-bit limbs).
        let cases: [(&[u32], &[u32]); 4] = [
            (&[0, 0, 0x8000, 0x7fff], &[1, 0, 0x8000]),
            (&[0, 0xfffe, 0, 0x8000], &[0xffff, 0x8000]),
            (&[0, 0, 0x8000_0000, 0x7fff_ffff], &[1, 0, 0x8000_0000]),
            (&[3, 0, 0x8000_0000], &[1, 0, 0x2000_0000]),
        ];
        for (a, d) in cases {
            let mut a = Nat(a.to_vec());
            a.trim();
            let mut d = Nat(d.to_vec());
            d.trim();
            check_div(&a, &d);
        }
    }
}
