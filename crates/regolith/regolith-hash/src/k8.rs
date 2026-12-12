//! `len_prefixed` and the CANON K8 carry hash (S-Q281 framing).

use crate::sha256::Sha256;

/// `u64_le(len(p)) p` for each part in order.
pub fn len_prefixed(parts: &[&[u8]]) -> Vec<u8> {
    let _ = parts;
    unimplemented!()
}

/// CANON K8: `sha256(len_prefixed(type@schema, canonical_body, c))`, `c` the concatenation of
/// the `computed_from` hashes sorted by raw bytes, each as its raw 32 bytes.
pub fn k8_hash(type_at_schema: &str, canonical_body: &[u8], computed_from: &[Sha256]) -> Sha256 {
    let _ = (type_at_schema, canonical_body, computed_from);
    unimplemented!()
}
