//! SHA-256 (FIPS 180-4), pure Rust, no dependency, and the `Sha256` digest type.

use std::fmt;

/// A SHA-256 digest. `Ord` is raw byte order (the K8 `computed_from` sort).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha256(pub [u8; 32]);

/// A hex digest that is not 64 lower-case hex digits (optionally after `sha256:`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HexError(pub String);

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a sha256 hex digest: {:?}", self.0)
    }
}

impl std::error::Error for HexError {}

impl Sha256 {
    /// The 64 lower-case hex digits.
    pub fn to_hex(&self) -> String {
        unimplemented!()
    }

    /// `sha256:<64 lower-case hex>`, the spelling carries use.
    pub fn to_prefixed(&self) -> String {
        unimplemented!()
    }

    /// Parse 64 lower-case hex digits, with or without the `sha256:` prefix.
    ///
    /// # Errors
    /// `HexError` for any other text (upper case included: the carry spelling is lower case).
    pub fn from_hex(s: &str) -> Result<Sha256, HexError> {
        let _ = s;
        unimplemented!()
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_prefixed())
    }
}

impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_prefixed())
    }
}

/// SHA-256 of `bytes`.
pub fn sha256(bytes: &[u8]) -> Sha256 {
    let _ = bytes;
    unimplemented!()
}
