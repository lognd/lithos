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
pub fn to_canonical(x: &Exact) -> String {
    let _ = x;
    unimplemented!()
}

/// Read a CN string; every other spelling of a number is refused.
///
/// # Errors
/// `CnError` when `s` is not in CN.
pub fn from_canonical(s: &str) -> Result<Exact, CnError> {
    let _ = s;
    unimplemented!()
}
