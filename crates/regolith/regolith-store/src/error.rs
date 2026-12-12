//! Why [`crate::Store::get`] refused.

use std::fmt;

use regolith_diag::{Code, Diagnostic};
use regolith_hash::Sha256;

use crate::Uri;

/// A refused blob read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// `M00106 store_ref_missing`: no readable regular file in the blob's slot.
    Missing {
        /// The citing hash.
        sha256: Sha256,
        /// What the file system said.
        reason: String,
    },
    /// `M00118 store_hash_mismatch`: the stored bytes hash to other than the citing hash.
    HashMismatch {
        /// The citing hash.
        cited: Sha256,
        /// The hash of the stored bytes.
        found: Sha256,
        /// The ref's hint.
        uri: Option<Uri>,
    },
    /// `M00118 store_hash_mismatch`: the hash agrees and the ref's byte count does not.
    SizeMismatch {
        /// The citing hash.
        sha256: Sha256,
        /// The count in the ref.
        cited: u64,
        /// The stored length.
        found: u64,
    },
}

impl StoreError {
    /// The diagnostic code.
    ///
    /// # Panics
    /// Never: both codes are literals that parse (the unit tests reach each).
    pub fn code(&self) -> Code {
        let text = match self {
            StoreError::Missing { .. } => "M00106",
            StoreError::HashMismatch { .. } | StoreError::SizeMismatch { .. } => "M00118",
        };
        text.parse().expect("a literal code")
    }

    /// The diagnostic, with the witness fields by name.
    pub fn to_diag(&self) -> Diagnostic {
        let d = Diagnostic::new(self.code());
        match self {
            StoreError::Missing { sha256, reason } => d
                .arg("h", sha256.to_prefixed())
                .witness("h", sha256.to_prefixed())
                .note(reason.clone()),
            StoreError::HashMismatch { cited, found, uri } => {
                // The template names the `<uri>`; a ref without one is named by its slot.
                let uri = uri.as_ref().map_or_else(
                    || format!(".lithos/store/{}", cited.to_hex()),
                    |u| u.as_str().to_owned(),
                );
                d.arg("uri", uri.clone())
                    .arg("h2", found.to_prefixed())
                    .arg("h", cited.to_prefixed())
                    .witness("uri", uri)
                    .witness("h2", found.to_prefixed())
                    .witness("h", cited.to_prefixed())
            }
            StoreError::SizeMismatch {
                sha256,
                cited,
                found,
            } => d
                .arg("h", sha256.to_prefixed())
                .witness("h", sha256.to_prefixed())
                .note(format!(
                    "the ref states {cited} bytes; the blob has {found}"
                )),
        }
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Missing { sha256, reason } => {
                write!(f, "M00106 store_ref_missing: {sha256}: {reason}")
            }
            StoreError::HashMismatch { cited, found, .. } => write!(
                f,
                "M00118 store_hash_mismatch: blob hashes to {found}, cited as {cited}"
            ),
            StoreError::SizeMismatch {
                sha256,
                cited,
                found,
            } => write!(
                f,
                "M00118 store_hash_mismatch: {sha256} has {found} bytes, cited as {cited}"
            ),
        }
    }
}

impl std::error::Error for StoreError {}
