//! Computed every build: integrity, freshness, the read check; and the two checks that need
//! the reading context, platform scope (`lithos derive`) and signatures (custody).

use regolith_diag::Diagnostic;
use regolith_hash::Sha256;

use crate::ProfileVersion;
use crate::carry::{Carry, Section, parse};
use crate::error::{AcceptError, Refusal, diag};
use crate::hashes::{hash, self_hash, self_hash_preimage};
use crate::kinds::KindRegistry;
use crate::lock::Lock;

/// Integrity (lithos 4.8, 2.4.6 check 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Integrity {
    /// `self_hash` (and `hash`, every role but `gate`) match the content.
    Intact,
    /// A stored hash does not match: `R26004 carry_hand_edited`.
    HandEdited,
    /// Not a carry this kernel accepts, or no readable `self_hash`.
    Malformed,
}

/// Why a carry is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaleReason {
    /// The recomputed `request_hash` differs from the stored one (`None`: none stored).
    RequestChanged {
        /// The stored `request_hash`.
        stored: Option<Sha256>,
        /// The recomputed one.
        recomputed: Sha256,
    },
    /// `lithos.lock` pins this subject at another K8 `hash`.
    LockedAt {
        /// The `[locked]` hash.
        locked: Sha256,
        /// This carry's `hash`.
        current: Sha256,
    },
}

/// Freshness (lithos 4.8, 2.4.6 check 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Freshness {
    /// Up to date.
    Fresh,
    /// Stale, with every reason.
    Stale(Vec<StaleReason>),
    /// Its subject no longer resolves: `R26003 subject_unresolved`.
    Orphaned,
}

/// The integrity of a parsed carry.
pub fn integrity(c: &Carry) -> Integrity {
    let Some(stored) = c.header_hash("self_hash") else {
        return Integrity::Malformed;
    };
    if stored != self_hash(c) {
        return Integrity::HandEdited;
    }
    if c.role() != "gate" {
        match c.header_hash("hash") {
            None => return Integrity::Malformed,
            Some(h) if h != hash(c) => return Integrity::HandEdited,
            Some(_) => {}
        }
    }
    Integrity::Intact
}

/// The integrity of carry bytes: `Malformed` when `parse` refuses them.
pub fn integrity_of_bytes(
    bytes: &[u8],
    registry: &KindRegistry,
    profiles: &[ProfileVersion],
) -> Integrity {
    match parse(bytes, registry, profiles) {
        Ok(c) => integrity(&c),
        Err(_) => Integrity::Malformed,
    }
}

/// Freshness against the request the caller recomputed and the lock.
pub fn freshness(c: &Carry, recomputed_request: Sha256, lock: &Lock) -> Freshness {
    freshness_of(c, Some(recomputed_request), lock)
}

/// Freshness; `None` for a carry whose subject no longer resolves (orphaned).
pub fn freshness_of(c: &Carry, recomputed_request: Option<Sha256>, lock: &Lock) -> Freshness {
    let Some(recomputed) = recomputed_request else {
        return Freshness::Orphaned;
    };
    let mut reasons = Vec::new();
    if c.role() != "intent" {
        let stored = c.header_hash("request_hash");
        if stored != Some(recomputed) {
            reasons.push(StaleReason::RequestChanged { stored, recomputed });
        }
    }
    if let Some(l) = lock.locked.iter().find(|l| l.id == c.subject()) {
        let current = hash(c);
        if l.hash != current {
            reasons.push(StaleReason::LockedAt {
                locked: l.hash,
                current,
            });
        }
    }
    if reasons.is_empty() {
        Freshness::Fresh
    } else {
        Freshness::Stale(reasons)
    }
}

/// The checks of a carry read (2.4.6 checks 4 to 6, without the checker re-run):
/// `R26004 carry_hand_edited`, `R26007 carry_failed`, `R26005 carry_stale`,
/// `R26003 subject_unresolved`.
pub fn read_check(c: &Carry, recomputed_request: Option<Sha256>, lock: &Lock) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let subject = c.subject().to_owned();
    match integrity(c) {
        Integrity::Intact => {}
        i => out.push(
            diag("R26004")
                .arg("subject", subject.clone())
                .witness("subject", subject.clone())
                .reason(if i == Integrity::Malformed {
                    "malformed"
                } else {
                    "self_hash"
                }),
        ),
    }
    if c.header().get("status") == Some("failed") {
        out.push(
            diag("R26007")
                .arg("subject", subject.clone())
                .witness("subject", subject.clone()),
        );
    }
    match freshness_of(c, recomputed_request, lock) {
        Freshness::Fresh => {}
        Freshness::Orphaned => {
            out.push(
                diag("R26003")
                    .arg("subject", subject.clone())
                    .witness("subject", subject),
            );
        }
        Freshness::Stale(rs) => {
            let mut d = diag("R26005")
                .arg("subject", subject.clone())
                .witness("subject", subject);
            for r in rs {
                d = d.note(match r {
                    StaleReason::RequestChanged { stored, recomputed } => format!(
                        "request_hash stored {}, recomputed {}",
                        stored.map_or_else(|| "none".to_owned(), |s| s.to_prefixed()),
                        recomputed.to_prefixed()
                    ),
                    StaleReason::LockedAt { locked, current } => format!(
                        "locked at {}, carry is {}",
                        locked.to_prefixed(),
                        current.to_prefixed()
                    ),
                });
            }
            out.push(d);
        }
    }
    out
}

/// `lithos derive` on `host`: a carry scoped to another host is not compared or replaced by
/// `hash` there.
///
/// # Errors
/// `R00813 platform_scope_mismatch`.
pub fn check_platform_scope(c: &Carry, host: &str) -> Result<(), AcceptError> {
    match c.header().get("platform_scope") {
        None | Some("any") => Ok(()),
        Some(s) if s == host => Ok(()),
        Some(s) => Err(AcceptError::new(
            Refusal::PlatformScopeMismatch,
            0,
            format!(
                "scoped to {s}; re-derive on {s}, or for a locked carry accept within repro_tol with --relock"
            ),
        )),
    }
}

/// An operator or lab key entry of the workspace manifest (lithos 4.8 Signing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorKey {
    /// The key name `signed_by` cites.
    pub name: String,
    /// First valid UTC date, `YYYY-MM-DD`, inclusive.
    pub valid_from: String,
    /// Last valid UTC date, `YYYY-MM-DD`, inclusive (through the end of that day).
    pub valid_to: String,
    /// The kind names this key may sign (`bench_result`).
    pub signs: Vec<String>,
}

/// Check the custody signature of a signed carry: key named, kind listed, `appended_at` in
/// the key's window, and `verify(key, preimage, signature text)` true. The preimage is the
/// [`self_hash_preimage`]; the cryptography is the caller's.
///
/// # Errors
/// `R00810 signature_invalid`.
pub fn check_signature(
    c: &Carry,
    keys: &[OperatorKey],
    appended_at: &str,
    verify: &dyn Fn(&OperatorKey, &[u8], &str) -> bool,
) -> Result<(), AcceptError> {
    let (cust, key) = signer(c, keys)?;
    if !key_signs(key, c.kind()) {
        return Err(bad_signature(format!(
            "key {} does not sign {}",
            key.name,
            c.kind()
        )));
    }
    if !in_window(key, appended_at) {
        return Err(bad_signature(format!(
            "appended_at {appended_at} outside {}..={}",
            key.valid_from, key.valid_to
        )));
    }
    let Some(sig) = cust.get("signature").and_then(|v| v.as_leaf()) else {
        return Err(bad_signature("no signature record".to_owned()));
    };
    if !verify(key, &self_hash_preimage(c), sig.text()) {
        return Err(bad_signature("the signature does not verify".to_owned()));
    }
    Ok(())
}

/// The `R00810 signature_invalid` refusal with its detail.
fn bad_signature(detail: String) -> AcceptError {
    AcceptError::new(Refusal::SignatureInvalid, 0, detail)
}

/// The custody section and the manifest key that `signed_by` names.
fn signer<'a>(
    c: &'a Carry,
    keys: &'a [OperatorKey],
) -> Result<(&'a Section, &'a OperatorKey), AcceptError> {
    let Some(cust) = c.custody() else {
        return Err(bad_signature("no ---custody section".to_owned()));
    };
    let Some(by) = cust.get("signed_by").and_then(|v| v.as_leaf()) else {
        return Err(bad_signature("no signed_by".to_owned()));
    };
    match keys.iter().find(|k| k.name == by.text()) {
        Some(key) => Ok((cust, key)),
        None => Err(bad_signature(format!(
            "key {} is not in the manifest",
            by.text()
        ))),
    }
}

/// Whether the key lists the kind (by any of its names) among those it may sign.
fn key_signs(key: &OperatorKey, kind: &str) -> bool {
    let names: Vec<String> = match KindRegistry::builtin().lookup(kind) {
        Ok(row) => {
            let mut n = row.names().to_vec();
            n.push(row.type_name().to_owned());
            n
        }
        Err(_) => vec![],
    };
    key.signs.iter().any(|s| names.contains(s))
}

/// Whether the day of `appended_at` is inside the key's validity window.
fn in_window(key: &OperatorKey, appended_at: &str) -> bool {
    let day = appended_at.get(..10).unwrap_or(appended_at);
    day >= key.valid_from.as_str() && day <= key.valid_to.as_str()
}
