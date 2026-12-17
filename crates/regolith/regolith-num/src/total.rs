//! Total `Exact` arithmetic for callers that have already excluded the failure cases (operands
//! pi-free or of equal pi power, non-zero divisor, pi power within `i16`). Each panics on a
//! violated precondition, which is a kernel defect, never an input error.

use crate::Exact;

/// `a + b`.
///
/// # Panics
/// When the pi powers differ and neither operand is zero.
#[must_use]
pub(crate) fn add(a: &Exact, b: &Exact) -> Exact {
    a.checked_add(b).expect("pi-free sum")
}

/// `a - b`.
///
/// # Panics
/// When the pi powers differ and neither operand is zero.
#[must_use]
pub(crate) fn sub(a: &Exact, b: &Exact) -> Exact {
    a.checked_sub(b).expect("pi-free difference")
}

/// `a * b`.
///
/// # Panics
/// When the pi power leaves `i16`.
#[must_use]
pub(crate) fn mul(a: &Exact, b: &Exact) -> Exact {
    a.checked_mul(b).expect("pi power within i16")
}

/// `a / b`.
///
/// # Panics
/// When `b` is zero or the pi power leaves `i16`.
#[must_use]
pub(crate) fn div(a: &Exact, b: &Exact) -> Exact {
    a.checked_div(b)
        .expect("non-zero divisor, pi power within i16")
}

/// `|a|`.
#[must_use]
pub(crate) fn abs(a: &Exact) -> Exact {
    if a.signum() < 0 {
        -a.clone()
    } else {
        a.clone()
    }
}
