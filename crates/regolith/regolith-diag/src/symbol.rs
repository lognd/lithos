//! `Symbol`: an identifier of the shared vocabulary (lithos 4.10 Shared types, IC-DIAG).
//!
//! A plain owned string with byte order; no interning in toolchain 0.1. `Ord` is byte order, so a
//! `BTreeMap<Symbol, _>` iterates the same on every host (OB6).

use std::fmt;

/// An identifier: a source name, a slug, a unit or a symbol of `LIR@1` and `Obj@1`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Symbol(String);

impl Symbol {
    /// A symbol holding `s` as written.
    pub fn new(s: impl Into<String>) -> Symbol {
        Symbol(s.into())
    }

    /// The text of the symbol.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Symbol {
    fn from(s: &str) -> Symbol {
        Symbol(s.to_owned())
    }
}

impl From<String> for Symbol {
    fn from(s: String) -> Symbol {
        Symbol(s)
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
