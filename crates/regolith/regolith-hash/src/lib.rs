//! `regolith-hash` (layer L1): SHA-256, `len_prefixed`, the canonical-JSON projection, the K8
//! hash, the canonical number form CN and the K7 semantic-hash S-expression encoding.
//!
//! Specified by lithos 4.10 and 14.4 (interface contract IC-HASH, task T04) and CANON K7, K8.
//! The vectors of record are `docs/spec/lithos/04_regolith/vectors/` (decision N14-L186).
//! No IEEE double enters any hash: numbers are exact (`regolith_num::Exact`) and travel as CN
//! strings. Building the K7 S-expression from an AST (`semantic_hash`) is `regolith-syntax`;
//! parsing a `.lart` file into the projection PJ is `regolith-carry`.

mod cn;
mod error;
mod jcs;
mod k7;
mod k8;
mod sha256;

pub use cn::{from_canonical, to_canonical};
pub use error::TextError;
pub use jcs::{CanonValue, canonical_json};
pub use k7::{K7_DOMAIN_TAG, LEAF_TAGS, Sexp, is_leaf_tag, k7_hash};
pub use k8::{k8_hash, len_prefixed};
/// The exact number of IC-NUM, re-exported for crates whose only edge is IC-HASH (lithos 14.2.2:
/// `regolith-rng`, whose `draw_u` returns it).
pub use regolith_num::Exact;
pub use sha256::{Sha256, sha256};
