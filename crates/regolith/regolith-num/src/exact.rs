//! `Exact`: `p/q * pi^k` in lowest terms (lithos 4.2).

use std::cmp::Ordering;
use std::fmt;

use crate::big::{Int, Nat};
use crate::{NumError, round_outward};

/// An exact magnitude `num/den * pi^pi_pow`: `den > 0`, lowest terms, and zero is `0/1 * pi^0`,
/// so structural equality is value equality.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Exact {
    num: Int,
    den: Nat,
    pi_pow: i16,
}

/// The largest decimal exponent `from_decimal` accepts (bounds memory on hostile input).
const MAX_DECIMAL_EXPONENT: i64 = 100_000;

impl Exact {
    pub(crate) fn from_parts(num: Int, den: Nat, pi_pow: i16) -> Exact {
        assert!(!den.is_zero(), "zero denominator");
        if num.is_zero() {
            return Exact {
                num,
                den: Nat::from_u64(1),
                pi_pow: 0,
            };
        }
        let g = num.mag().gcd(&den);
        if g.is_one() {
            return Exact { num, den, pi_pow };
        }
        let n = Int::new(num.is_neg(), num.mag().divrem(&g).0);
        Exact {
            num: n,
            den: den.divrem(&g).0,
            pi_pow,
        }
    }

    pub(crate) fn num(&self) -> &Int {
        &self.num
    }

    pub(crate) fn den(&self) -> &Nat {
        &self.den
    }

    /// The rational part `num/den` (pi power dropped).
    pub(crate) fn rational(&self) -> Exact {
        Exact {
            num: self.num.clone(),
            den: self.den.clone(),
            pi_pow: 0,
        }
    }

    /// Zero.
    pub fn zero() -> Exact {
        Exact {
            num: Int::default(),
            den: Nat::from_u64(1),
            pi_pow: 0,
        }
    }

    /// One.
    pub fn one() -> Exact {
        Exact::from_int(1)
    }

    /// The integer `v`.
    pub fn from_int(v: i64) -> Exact {
        Exact::from_parts(Int::from_i64(v), Nat::from_u64(1), 0)
    }

    /// `num/den` in lowest terms.
    ///
    /// # Errors
    /// `NumError::DivisionByZero` when `den == 0`.
    pub fn ratio(num: i64, den: i64) -> Result<Exact, NumError> {
        if den == 0 {
            return Err(NumError::DivisionByZero);
        }
        let n = Int::from_i64(num);
        let n = if den < 0 { n.neg() } else { n };
        Ok(Exact::from_parts(n, Nat::from_u64(den.unsigned_abs()), 0))
    }

    /// `pi^k`.
    pub fn pi(k: i16) -> Exact {
        Exact {
            num: Int::from_i64(1),
            den: Nat::from_u64(1),
            pi_pow: k,
        }
    }

    /// The power of pi; `0` for a rational and for zero.
    pub fn pi_pow(&self) -> i16 {
        self.pi_pow
    }

    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// `-1`, `0` or `1`.
    pub fn signum(&self) -> i8 {
        if self.num.is_zero() {
            0
        } else if self.num.is_neg() {
            -1
        } else {
            1
        }
    }

    /// Parse a decimal literal: `[+-]` then the `DEC` production of grammar.ebnf (`_` digit
    /// groups, optional fraction, optional `e`/`E` exponent). The result is exact; never a float.
    ///
    /// # Errors
    /// `NumError::Syntax` for anything outside that grammar.
    pub fn from_decimal(s: &str) -> Result<Exact, NumError> {
        parse_decimal(s).ok_or_else(|| NumError::Syntax(s.to_owned()))
    }

    /// The shortest plain decimal (`-?(0|[1-9][0-9]*)(\.[0-9]*[1-9])?`, no exponent) equal to
    /// `self`. `from_decimal(to_shortest_decimal(x)) == x` and, for a string `s` of that form,
    /// `to_shortest_decimal(from_decimal(s)) == s`.
    ///
    /// # Errors
    /// `NumError::NotDecimal` when `self` has no finite decimal (`1/3`, any non-zero pi power).
    pub fn to_shortest_decimal(&self) -> Result<String, NumError> {
        if self.pi_pow != 0 {
            return Err(NumError::NotDecimal);
        }
        let twos = self.den.trailing_zeros();
        let mut rest = self.den.shr(twos);
        let mut fives = 0u64;
        loop {
            let (q, r) = rest.divrem_small(5);
            if r != 0 {
                break;
            }
            rest = q;
            fives += 1;
        }
        if !rest.is_one() {
            return Err(NumError::NotDecimal);
        }
        let places = twos.max(fives);
        // num * 10^places / den is an integer.
        let k = u32::try_from(places).map_err(|_| NumError::NotDecimal)?;
        let scaled = self
            .num
            .mag()
            .mul(&Nat::from_u64(10).pow(k))
            .divrem(&self.den)
            .0;
        let digits = scaled.to_decimal();
        let places = usize::try_from(places).map_err(|_| NumError::NotDecimal)?;
        let mut out = String::new();
        if self.num.is_neg() {
            out.push('-');
        }
        if places == 0 {
            out.push_str(&digits);
        } else {
            let padded = format!("{digits:0>width$}", width = places + 1);
            let (int, frac) = padded.split_at(padded.len() - places);
            out.push_str(int);
            out.push('.');
            out.push_str(frac.trim_end_matches('0'));
        }
        Ok(out)
    }

    /// The one CN spelling of `self` (CANON K8): `dec` iff the denominator divides a power of
    /// ten, else `p/q` in lowest terms; `*pi^k` iff `k != 0`; zero is `0` whatever `k`. Total.
    pub fn to_canonical(&self) -> String {
        if self.is_zero() {
            return "0".to_owned();
        }
        let mut out = self.rational().to_shortest_decimal().unwrap_or_else(|_| {
            let sign = if self.num.is_neg() { "-" } else { "" };
            format!(
                "{sign}{}/{}",
                self.num.mag().to_decimal(),
                self.den.to_decimal()
            )
        });
        if self.pi_pow != 0 {
            out.push_str("*pi^");
            out.push_str(&self.pi_pow.to_string());
        }
        out
    }

    /// Read a CN string (CANON K8); every other spelling of a number is refused, so
    /// `to_canonical(from_canonical(s)) == s` for every accepted `s`.
    ///
    /// # Errors
    /// `NumError::NotCanonical` when `s` is not in CN (`R00805 number_not_exact` at the caller).
    pub fn from_canonical(s: &str) -> Result<Exact, NumError> {
        parse_canonical(s)
            .filter(|x| x.to_canonical() == s)
            .ok_or_else(|| NumError::NotCanonical(s.to_owned()))
    }

    /// `self + o`.
    ///
    /// # Errors
    /// `NumError::MixedPiPowers` when both are non-zero with unequal pi powers (the caller
    /// reports `R25220 pi_powers_inexact` where an exact value is required).
    pub fn checked_add(&self, o: &Exact) -> Result<Exact, NumError> {
        if self.is_zero() {
            return Ok(o.clone());
        }
        if o.is_zero() {
            return Ok(self.clone());
        }
        if self.pi_pow != o.pi_pow {
            return Err(NumError::MixedPiPowers);
        }
        let num = self.num.mul_nat(&o.den).add(&o.num.mul_nat(&self.den));
        Ok(Exact::from_parts(num, self.den.mul(&o.den), self.pi_pow))
    }

    /// `self - o`.
    ///
    /// # Errors
    /// As [`Exact::checked_add`].
    pub fn checked_sub(&self, o: &Exact) -> Result<Exact, NumError> {
        self.checked_add(&-o.clone())
    }

    /// `self * o`; pi powers add.
    ///
    /// # Errors
    /// `NumError::PiPowerOverflow` when the pi power leaves `i16`.
    pub fn checked_mul(&self, o: &Exact) -> Result<Exact, NumError> {
        if self.is_zero() || o.is_zero() {
            return Ok(Exact::zero());
        }
        let k = self
            .pi_pow
            .checked_add(o.pi_pow)
            .ok_or(NumError::PiPowerOverflow)?;
        Ok(Exact::from_parts(
            self.num.mul(&o.num),
            self.den.mul(&o.den),
            k,
        ))
    }

    /// `self / o`; pi powers subtract.
    ///
    /// # Errors
    /// `NumError::DivisionByZero` when `o` is zero; `NumError::PiPowerOverflow`.
    pub fn checked_div(&self, o: &Exact) -> Result<Exact, NumError> {
        self.checked_mul(&o.recip()?)
    }

    fn recip(&self) -> Result<Exact, NumError> {
        if self.is_zero() {
            return Err(NumError::DivisionByZero);
        }
        let k = self.pi_pow.checked_neg().ok_or(NumError::PiPowerOverflow)?;
        Ok(Exact {
            num: Int::new(self.num.is_neg(), self.den.clone()),
            den: self.num.mag().clone(),
            pi_pow: k,
        })
    }

    /// `self^(p/q)`, exact or refused (unit exponents such as `Hz^(1/2)`, lithos 4.3).
    ///
    /// # Errors
    /// `NumError::NotExact` when the root is irrational (or an even root of a negative);
    /// `NumError::DivisionByZero` for `q == 0` or a negative power of zero;
    /// `NumError::PiPowerOverflow`.
    pub fn checked_pow_ratio(&self, p: i32, q: u32) -> Result<Exact, NumError> {
        if q == 0 {
            return Err(NumError::DivisionByZero);
        }
        let g = gcd_u32(p.unsigned_abs(), q);
        let (p, q) = (p / i32::try_from(g).map_err(|_| NumError::NotExact)?, q / g);
        if self.is_zero() {
            return match p.cmp(&0) {
                Ordering::Less => Err(NumError::DivisionByZero),
                Ordering::Equal => Ok(Exact::one()),
                Ordering::Greater => Ok(Exact::zero()),
            };
        }
        let qi = i64::from(q);
        let k = i64::from(self.pi_pow) * i64::from(p);
        if k % qi != 0 {
            return Err(NumError::NotExact);
        }
        let k = i16::try_from(k / qi).map_err(|_| NumError::PiPowerOverflow)?;
        if self.num.is_neg() && q % 2 == 0 {
            return Err(NumError::NotExact);
        }
        let rn = self.num.mag().exact_root(q).ok_or(NumError::NotExact)?;
        let rd = self.den.exact_root(q).ok_or(NumError::NotExact)?;
        let e = p.unsigned_abs();
        let neg = self.num.is_neg() && p % 2 != 0;
        let (n, d) = if p >= 0 {
            (rn.pow(e), rd.pow(e))
        } else {
            (rd.pow(e), rn.pow(e))
        };
        Ok(Exact::from_parts(Int::new(neg, n), d, k))
    }
}

fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl std::ops::Neg for Exact {
    type Output = Exact;
    fn neg(self) -> Exact {
        Exact {
            num: self.num.neg(),
            den: self.den,
            pi_pow: self.pi_pow,
        }
    }
}

/// Total order. Equal pi powers compare by cross multiplication; unequal powers by refining
/// outward enclosures until they separate (pi is transcendental, so they always do).
impl Ord for Exact {
    fn cmp(&self, o: &Exact) -> Ordering {
        let (s, t) = (self.signum(), o.signum());
        if s != t || s == 0 {
            return s.cmp(&t);
        }
        if self.pi_pow == o.pi_pow {
            return self.num.mul_nat(&o.den).cmp(&o.num.mul_nat(&self.den));
        }
        let mut prec = 64;
        loop {
            let a = round_outward(self, prec);
            let b = round_outward(o, prec);
            if a.hi() < b.lo() {
                return Ordering::Less;
            }
            if b.hi() < a.lo() {
                return Ordering::Greater;
            }
            prec = prec.saturating_mul(2);
        }
    }
}

impl PartialOrd for Exact {
    fn partial_cmp(&self, o: &Exact) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Debug form `p/q*pi^k` (diagnostic text only; not a canonical serialisation).
impl fmt::Debug for Exact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.num.is_neg() {
            f.write_str("-")?;
        }
        f.write_str(&self.num.mag().to_decimal())?;
        if !self.den.is_one() {
            write!(f, "/{}", self.den.to_decimal())?;
        }
        if self.pi_pow != 0 {
            write!(f, "*pi^{}", self.pi_pow)?;
        }
        Ok(())
    }
}

/// Digits with `_` groups: `[0-9]+(_[0-9]+)*`; returns the digits and the rest.
fn grouped_digits(s: &[u8]) -> Option<(Vec<u8>, &[u8])> {
    let mut digits = Vec::new();
    let mut i = 0;
    loop {
        let start = i;
        while i < s.len() && s[i].is_ascii_digit() {
            digits.push(s[i]);
            i += 1;
        }
        if i == start {
            return None;
        }
        if i + 1 < s.len() && s[i] == b'_' && s[i + 1].is_ascii_digit() {
            i += 1;
        } else {
            return Some((digits, &s[i..]));
        }
    }
}

fn parse_decimal(s: &str) -> Option<Exact> {
    let mut b = s.as_bytes();
    let neg = match b.first() {
        Some(b'-') => {
            b = &b[1..];
            true
        }
        Some(b'+') => {
            b = &b[1..];
            false
        }
        _ => false,
    };
    let (int, rest) = grouped_digits(b)?;
    if int.len() > 1 && int[0] == b'0' {
        return None;
    }
    if int[0] == b'0' && rest.first() == Some(&b'_') {
        return None;
    }
    let mut digits = int;
    let mut rest = rest;
    let mut frac_len = 0i64;
    if rest.first() == Some(&b'.') {
        let (frac, r) = grouped_digits(&rest[1..])?;
        frac_len = i64::try_from(frac.len()).ok()?;
        digits.extend_from_slice(&frac);
        rest = r;
    }
    let mut exp = 0i64;
    if let Some(&c) = rest.first()
        && (c == b'e' || c == b'E')
    {
        let mut r = &rest[1..];
        let eneg = match r.first() {
            Some(b'-') => {
                r = &r[1..];
                true
            }
            Some(b'+') => {
                r = &r[1..];
                false
            }
            _ => false,
        };
        if r.is_empty() || !r.iter().all(u8::is_ascii_digit) || r.len() > 7 {
            return None;
        }
        let v: i64 = std::str::from_utf8(r).ok()?.parse().ok()?;
        exp = if eneg { -v } else { v };
        rest = &[];
    }
    if !rest.is_empty() || exp.abs() > MAX_DECIMAL_EXPONENT {
        return None;
    }
    let mag = Nat::from_digits(&digits);
    let net = exp - frac_len;
    let ten = Nat::from_u64(10);
    let pow = u32::try_from(net.unsigned_abs()).ok()?;
    let (num, den) = if net >= 0 {
        (mag.mul(&ten.pow(pow)), Nat::from_u64(1))
    } else {
        (mag, ten.pow(pow))
    };
    Some(Exact::from_parts(Int::new(neg, num), den, 0))
}

/// The `cn` grammar of CANON K8, loosely in one respect: lowest terms, the dec/frac choice and
/// the zero rule are enforced by the round trip in `from_canonical`.
fn parse_canonical(s: &str) -> Option<Exact> {
    if s == "0" {
        return Some(Exact::zero());
    }
    let (neg, rest) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (mag, k) = match rest.split_once("*pi^") {
        Some((m, sint)) => (m, cn_sint(sint)?),
        None => (rest, 0),
    };
    let m = if let Some((p, q)) = mag.split_once('/') {
        if !cn_pos(p) || !cn_pos(q) {
            return None;
        }
        cn_dec(p)?.checked_div(&cn_dec(q)?).ok()?
    } else if let Some((int, frac)) = mag.split_once('.') {
        let frac_ok =
            !frac.is_empty() && frac.bytes().all(|c| c.is_ascii_digit()) && !frac.ends_with('0');
        if !cn_int(int) || !frac_ok {
            return None;
        }
        cn_dec(mag)?
    } else {
        if !cn_int(mag) {
            return None;
        }
        cn_dec(mag)?
    };
    let num = if neg { m.num.neg() } else { m.num };
    Some(Exact::from_parts(num, m.den, k))
}

fn cn_dec(digits: &str) -> Option<Exact> {
    Exact::from_decimal(digits).ok()
}

/// `pos := nz digit*`.
fn cn_pos(s: &str) -> bool {
    let b = s.as_bytes();
    matches!(b.first(), Some(b'1'..=b'9')) && b.iter().all(u8::is_ascii_digit)
}

/// `int := "0" | pos`.
fn cn_int(s: &str) -> bool {
    s == "0" || cn_pos(s)
}

/// `sint := [ "-" ] pos`, within `i16`.
fn cn_sint(s: &str) -> Option<i16> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if !cn_pos(digits) {
        return None;
    }
    s.parse().ok()
}
