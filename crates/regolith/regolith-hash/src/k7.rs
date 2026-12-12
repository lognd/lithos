//! The CANON K7 semantic-hash S-expression: the K7 Tag table leaves and nodes, the byte
//! encoding `enc` (S-Q281) and `hash = sha256(lp("lithos.k7.sexp") enc(root))`.

use std::fmt;

use crate::sha256::Sha256;

/// The K7 domain tag.
pub const K7_DOMAIN_TAG: &str = "lithos.k7.sexp";

/// The leaf tags of the K7 Tag table; every other tag (including `rule:<production>`) is a node.
pub const LEAF_TAGS: [&str; 14] = [
    "num", "dim", "kind", "unit", "path", "name", "str", "bits", "kw", "op", "subject", "date",
    "nil", "tok",
];

/// Whether `tag` is a leaf tag of the K7 Tag table.
pub fn is_leaf_tag(tag: &str) -> bool {
    LEAF_TAGS.contains(&tag)
}

/// A K7 S-expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sexp {
    /// `enc = 0x4C lp(tag) lp(payload)`.
    Leaf {
        /// An ASCII leaf tag.
        tag: String,
        /// The payload, UTF-8 with no normalisation.
        payload: String,
    },
    /// `enc = 0x4E lp(tag) u64_le(n) enc(c1) .. enc(cn)`.
    Node {
        /// An ASCII node tag.
        tag: String,
        /// The children in source order.
        children: Vec<Sexp>,
    },
}

/// A text S-expression that does not read (the vector notation, `(bin (op "+") ..)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SexpTextError {
    /// Byte offset of the fault.
    pub at: usize,
    /// What was wrong.
    pub what: &'static str,
}

impl fmt::Display for SexpTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "s-expression text invalid at byte {}: {}", self.at, self.what)
    }
}

impl std::error::Error for SexpTextError {}

impl Sexp {
    /// A leaf.
    pub fn leaf(tag: &str, payload: &str) -> Sexp {
        Sexp::Leaf {
            tag: tag.to_owned(),
            payload: payload.to_owned(),
        }
    }

    /// A node.
    pub fn node(tag: &str, children: Vec<Sexp>) -> Sexp {
        Sexp::Node {
            tag: tag.to_owned(),
            children,
        }
    }

    /// The K7 byte encoding `enc`.
    pub fn encode(&self) -> Vec<u8> {
        unimplemented!()
    }

    /// The vector notation: a leaf `(tag "payload")` (`\"` and `\\` escaped; `nil` prints
    /// `(nil)`), a node `(tag c1 .. cn)` with single spaces.
    pub fn to_text(&self) -> String {
        unimplemented!()
    }

    /// Read the vector notation (the inverse of `to_text`).
    ///
    /// # Errors
    /// `SexpTextError` for malformed text, a leaf tag used as a node or a node tag given a payload.
    pub fn parse_text(s: &str) -> Result<Sexp, SexpTextError> {
        let _ = s;
        unimplemented!()
    }
}

/// CANON K7 (6): `sha256(lp("lithos.k7.sexp") enc(root))`.
pub fn k7_hash(root: &Sexp) -> Sha256 {
    let _ = root;
    unimplemented!()
}
