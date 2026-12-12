//! CN, the canonical number (CANON K8, Canonical text and projection).

use std::fmt;

use regolith_num::Exact;

/// A string that is not a number in CN. The carry reader reports it as
/// `R00805 number_not_exact`; this crate emits no diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CnError(pub String);

impl fmt::Display for CnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a canonical number (CN): {:?}", self.0)
    }
}

impl std::error::Error for CnError {}

/// The one CN spelling of `x`.
///
/// `dec` iff the denominator divides a power of ten, else `p/q`; `*pi^k` iff `k != 0`; zero is
/// `0` whatever `k`.
pub fn to_canonical(x: &Exact) -> String {
    if x.is_zero() {
        return "0".to_owned();
    }
    let k = x.pi_pow();
    let r = rational_part(x);
    // IC-NUM exposes no numerator or denominator; its `Debug` form is `[-]p[/q]` in lowest
    // terms for a rational, which is the CN `frac` spelling when the decimal does not exist.
    let mut out = r.to_shortest_decimal().unwrap_or_else(|_| format!("{r:?}"));
    if k != 0 {
        out.push_str("*pi^");
        out.push_str(&k.to_string());
    }
    out
}

/// `x / pi^k` for `x = p/q * pi^k`, in two steps so `k = i16::MIN` cannot overflow.
fn rational_part(x: &Exact) -> Exact {
    let k = x.pi_pow();
    let half = k / 2;
    let unpi = |v: &Exact, by: i16| {
        v.checked_mul(&Exact::pi(-by))
            .expect("|by| <= 16384 and the pi powers cancel")
    };
    unpi(&unpi(x, half), k - half)
}

/// Read a CN string; every other spelling of a number is refused.
///
/// # Errors
/// `CnError` when `s` is not in CN.
pub fn from_canonical(s: &str) -> Result<Exact, CnError> {
    parse(s)
        .filter(|x| to_canonical(x) == s)
        .ok_or_else(|| CnError(s.to_owned()))
}

/// The `cn` grammar, loosely in one respect (lowest terms, the dec/frac choice and the zero
/// rule are enforced by the round trip in `from_canonical`).
fn parse(s: &str) -> Option<Exact> {
    if s == "0" {
        return Some(Exact::zero());
    }
    let (neg, rest) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (mag, k) = match rest.split_once("*pi^") {
        Some((m, sint)) => (m, parse_sint(sint)?),
        None => (rest, 0),
    };
    let m = if let Some((p, q)) = mag.split_once('/') {
        if !is_pos(p) || !is_pos(q) {
            return None;
        }
        dec(p)?.checked_div(&dec(q)?).ok()?
    } else if let Some((int, frac)) = mag.split_once('.') {
        let frac_ok =
            !frac.is_empty() && frac.bytes().all(|c| c.is_ascii_digit()) && !frac.ends_with('0');
        if !is_int(int) || !frac_ok {
            return None;
        }
        dec(mag)?
    } else {
        if !is_int(mag) {
            return None;
        }
        dec(mag)?
    };
    let v = m.checked_mul(&Exact::pi(k)).ok()?;
    Some(if neg { -v } else { v })
}

fn dec(digits: &str) -> Option<Exact> {
    Exact::from_decimal(digits).ok()
}

/// `pos := nz digit*`.
fn is_pos(s: &str) -> bool {
    let b = s.as_bytes();
    matches!(b.first(), Some(b'1'..=b'9')) && b.iter().all(u8::is_ascii_digit)
}

/// `int := "0" | pos`.
fn is_int(s: &str) -> bool {
    s == "0" || is_pos(s)
}

/// `sint := [ "-" ] pos`, within `i16`.
fn parse_sint(s: &str) -> Option<i16> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if !is_pos(digits) {
        return None;
    }
    s.parse().ok()
}
