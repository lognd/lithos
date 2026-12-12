//! `len_prefixed` and the CANON K8 carry hash (S-Q281 framing).

use crate::sha256::{Sha256, sha256};

/// `u64_le(len(p)) p` for each part in order.
pub fn len_prefixed(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(parts.iter().map(|p| p.len() + 8).sum());
    for p in parts {
        out.extend_from_slice(&(p.len() as u64).to_le_bytes());
        out.extend_from_slice(p);
    }
    out
}

/// CANON K8: `sha256(len_prefixed(type@schema, canonical_body, c))`, `c` the concatenation of
/// the `computed_from` hashes sorted by raw bytes, each as its raw 32 bytes.
pub fn k8_hash(type_at_schema: &str, canonical_body: &[u8], computed_from: &[Sha256]) -> Sha256 {
    let mut sorted = computed_from.to_vec();
    sorted.sort_unstable();
    let c: Vec<u8> = sorted.iter().flat_map(|h| h.0).collect();
    sha256(&len_prefixed(&[
        type_at_schema.as_bytes(),
        canonical_body,
        &c,
    ]))
}
