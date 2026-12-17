//! `regolith-num` (layer L0): exact magnitudes, dyadic rationals, closed intervals, outward rounding, the arithmetic-mode enum.
//!
//! Specified by lithos 4.2 and 14.4 (interface contract IC-NUM, task T01). The integers are a
//! private pure-Rust bigint (no dependency), so a result never depends on the host. No `f32` or
//! `f64` appears in any public signature. Canonical serialisation and hashing are not here (IC-HASH).

// Arithmetic code names its values as the math does (p, q, a, b, ...).
#![allow(clippy::many_single_char_names)]

mod big;
mod exact;
mod interval;
mod total;

use std::fmt;

pub use exact::Exact;
pub use interval::{Dyadic, Interval, ceil_bits, floor_bits, round_outward};

/// Errors of IC-NUM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumError {
    /// The text is not a decimal literal; carries the text.
    Syntax(String),
    /// Division by zero (or a zero denominator).
    DivisionByZero,
    /// A sum of two different pi powers is not exact (`R25220 pi_powers_inexact` at the caller).
    MixedPiPowers,
    /// A pi power left `i16`.
    PiPowerOverflow,
    /// The value has no finite decimal.
    NotDecimal,
    /// The result is irrational (an inexact root).
    NotExact,
    /// An interval with `lo > hi`.
    InvertedInterval,
    /// Not a number in CN (CANON K8); carries the text (`R00805 number_not_exact` at the caller).
    NotCanonical(String),
}

impl fmt::Display for NumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NumError::Syntax(s) => write!(f, "not a decimal literal: {s:?}"),
            NumError::DivisionByZero => f.write_str("division by zero"),
            NumError::MixedPiPowers => f.write_str("mixed pi powers are not exact"),
            NumError::PiPowerOverflow => f.write_str("pi power out of range"),
            NumError::NotDecimal => f.write_str("value has no finite decimal"),
            NumError::NotExact => f.write_str("result is not exact"),
            NumError::InvertedInterval => f.write_str("interval with lo > hi"),
            NumError::NotCanonical(s) => write!(f, "not a canonical number (CN): {s:?}"),
        }
    }
}

impl std::error::Error for NumError {}

/// The one arithmetic-mode enum (lithos 4.9): overflow traps, wraps or saturates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Overflow is an error.
    Trap,
    /// Overflow wraps modulo the width.
    Wrap,
    /// Overflow saturates at the range end.
    Sat,
}

/// Verdict of an interval against a number; every point is read (lithos 4.2, decision Q204).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmp {
    /// Every point satisfies the comparison (proved).
    Holds,
    /// No point satisfies it (refuted); carries the witness.
    Fails(Exact),
    /// Some points do, some do not.
    Indeterminate,
}

/// `x <= c`: `Holds` when `x.hi <= c`, `Fails(x.lo)` when `x.lo > c`, otherwise `Indeterminate`.
pub fn compare_le(x: &Interval<Exact>, c: &Exact) -> Cmp {
    if x.hi() <= c {
        Cmp::Holds
    } else if x.lo() > c {
        Cmp::Fails(x.lo().clone())
    } else {
        Cmp::Indeterminate
    }
}
