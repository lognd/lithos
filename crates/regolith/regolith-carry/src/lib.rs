//! `regolith-carry` (layer L3): the `.lart` file, the kinds registry, the acceptance matrix,
//! integrity and freshness, and the lock type `Lock`.
//!
//! Specified by lithos 4.8 and 14.1 (interface contract IC-CARRY in lithos 4.10, task T05);
//! CANON K8 (file, canonical text, projection, hash rule), K21 (lock, store), K36
//! (`computed_from`). Its edges are the rows of lithos 14.2.2: num, hash, store, diag.
//!
//! - [`parse`] is the acceptance matrix: `R00801 format_version_unsupported` to
//!   `R00813 platform_scope_mismatch`, and `R26002 registry_mismatch`; [`print()`] is the one
//!   canonical printer, and `print(parse(x)) == x` for every accepted `x`.
//! - [`canonical_body`], [`hash`], [`self_hash`], [`request_hash`] are the CANON K8 hashes.
//! - [`integrity`], [`freshness`], [`read_check`] are computed every build
//!   (`R26004 carry_hand_edited`, `R26005 carry_stale`, `R26003 subject_unresolved`,
//!   `R26007 carry_failed`).
//! - [`Lock`] reads and prints `lithos.lock` (`M00108 lock_conflict_markers`,
//!   `M00101 lock_mismatch`); this crate opens no file.

mod carry;
mod check;
mod error;
mod hashes;
mod kinds;
mod lock;
mod value;

pub use carry::{
    Carry, CarryRef, Envelope, HEADER_ORDER, Header, INLINE_LIMIT, Request, SECTION_ORDER, Section,
    SectionName, parse, print,
};
pub use check::{
    Freshness, Integrity, OperatorKey, StaleReason, check_platform_scope, check_signature,
    freshness, freshness_of, integrity, integrity_of_bytes, read_check,
};
pub use error::{AcceptError, EMITTED_CODES, Refusal};
pub use hashes::{
    NumericEnv, ProducerId, SELF_TOKEN, SIG_TOKEN, canonical_body, hash, request_hash, self_hash,
    self_hash_preimage,
};
pub use kinds::{KindRegistry, KindRole, KindRow};
pub use lock::{ComputedLine, EngineLine, Lock, LockEntry, LockedLine, RefdesLine, StoreLine};
pub use regolith_hash::Sha256;
pub use value::{Leaf, LeafClass, Value, unquote};

/// A numeric profile version string (`regolith-profile 1`). IC-HASH names
/// `regolith_hash::ProfileVersion` as its home; until that type exists this crate holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProfileVersion(pub &'static str);

/// Profile v1 (lithos 4.7): the bytes that enter every `request_hash`.
pub const PROFILE_V1: ProfileVersion = ProfileVersion("regolith-profile 1");
