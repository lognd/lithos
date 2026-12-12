//! CN, the canonical number (CANON K8, Canonical text and projection).
//!
//! IC-NUM owns the one printer and reader (`Exact::to_canonical`, `Exact::from_canonical`); these
//! are thin re-exports in this crate's error type.

use regolith_num::Exact;

use crate::error::TextError;

/// The one CN spelling of `x` (`Exact::to_canonical`).
pub fn to_canonical(x: &Exact) -> String {
    x.to_canonical()
}

/// Read a CN string; every other spelling of a number is refused (`Exact::from_canonical`).
///
/// # Errors
/// `TextError::NotCanonical` when `s` is not in CN.
pub fn from_canonical(s: &str) -> Result<Exact, TextError> {
    Exact::from_canonical(s).map_err(|_| TextError::NotCanonical(s.to_owned()))
}
