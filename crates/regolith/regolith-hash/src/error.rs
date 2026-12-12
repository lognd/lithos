//! The one error type of this crate: text that does not read as the form it claims to be.

use std::fmt;

/// Text that is not the canonical form a reader of this crate expects. The carry reader maps
/// `NotCanonical` to `R00805 number_not_exact`; this crate emits no diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextError {
    /// Not a number in CN (CANON K8); carries the text.
    NotCanonical(String),
    /// Not 64 lower-case hex digits (optionally after `sha256:`); carries the text.
    NotHex(String),
    /// The K7 vector notation does not read.
    Sexp {
        /// Byte offset of the fault.
        at: usize,
        /// What was wrong.
        what: &'static str,
    },
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TextError::NotCanonical(s) => write!(f, "not a canonical number (CN): {s:?}"),
            TextError::NotHex(s) => write!(f, "not a sha256 hex digest: {s:?}"),
            TextError::Sexp { at, what } => {
                write!(f, "s-expression text invalid at byte {at}: {what}")
            }
        }
    }
}

impl std::error::Error for TextError {}
