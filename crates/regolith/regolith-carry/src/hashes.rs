//! `canonical_body`, `hash`, `self_hash`, `request_hash` (CANON K8; lithos 4.8 The four hash
//! names).

use std::collections::BTreeMap;

use regolith_hash::{CanonValue, Sha256, canonical_json, k8_hash, len_prefixed, sha256};

use crate::ProfileVersion;
use crate::carry::{Carry, PrintMode, Section, SectionName, print_with};
use crate::value::{Leaf, LeafClass, Value};

/// The token that stands for the `self_hash` field in its own preimage.
pub const SELF_TOKEN: &str = "sha256:@@LITHOS_SELF@@";
/// The token that stands for a `---custody` `signature` record in the self-hash preimage.
pub const SIG_TOKEN: &str = "@@LITHOS_SIG@@";

/// A producer id and its exact version.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProducerId {
    /// The producer id (`cup`, `feldspar-stats`).
    pub id: String,
    /// The exact version (`0.1.0`).
    pub version: String,
}

impl ProducerId {
    /// A producer id.
    pub fn new(id: &str, version: &str) -> ProducerId {
        ProducerId {
            id: id.to_owned(),
            version: version.to_owned(),
        }
    }
}

/// The numeric environment header value as written (empty when absent).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NumericEnv(pub String);

impl NumericEnv {
    /// A numeric environment.
    pub fn new(text: &str) -> NumericEnv {
        NumericEnv(text.to_owned())
    }
}

const NO_BODY_HASH: [&str; 2] = ["Plant@1", "Fit@1"];

/// RFC 8785 canonical JSON of the projection PJ (CANON K8): the header minus `hash`,
/// `self_hash` and the envelope, each hashed section, `---notes` never; `body_hash` removed
/// from the `---values` of `Plant@1` and `Fit@1`.
pub fn canonical_body(c: &Carry) -> Vec<u8> {
    let mut top = BTreeMap::new();
    let header: BTreeMap<String, CanonValue> = c
        .header()
        .lines()
        .iter()
        .filter(|(k, _)| k != "hash" && k != "self_hash")
        .map(|(k, v)| (k.clone(), CanonValue::String(v.clone())))
        .collect();
    top.insert("header".to_owned(), CanonValue::Object(header));
    for s in [
        SectionName::Request,
        SectionName::Values,
        SectionName::Claims,
        SectionName::Waivers,
        SectionName::Custody,
    ] {
        if let Some(sec) = c.section(s) {
            let mut obj: BTreeMap<String, CanonValue> = sec
                .records()
                .iter()
                .map(|(k, v)| (k.clone(), v.project()))
                .collect();
            if s == SectionName::Values && NO_BODY_HASH.contains(&c.kind()) {
                obj.remove("body_hash");
            }
            top.insert(s.as_str().to_owned(), CanonValue::Object(obj));
        }
    }
    canonical_json(&CanonValue::Object(top))
}

/// The K8 ledger identity: `sha256(len_prefixed(type@schema, canonical_body, sorted
/// computed_from hashes))`.
pub fn hash(c: &Carry) -> Sha256 {
    identity_of(c, &canonical_body(c))
}

/// The K8 identity of `c` over an already built canonical `body`.
fn identity_of(c: &Carry, body: &[u8]) -> Sha256 {
    let cf: Vec<Sha256> = c
        .envelope()
        .computed_from
        .as_ref()
        .map(|l| l.iter().map(|r| r.hash).collect())
        .unwrap_or_default();
    k8_hash(c.kind(), body, &cf)
}

/// The bytes `self_hash` covers and a signature signs: the printed file minus `---notes`,
/// the `self_hash` field replaced by its token and a `---custody` `signature` record by its.
pub fn self_hash_preimage(c: &Carry) -> Vec<u8> {
    let mut x = c.clone();
    x.header_mut().set("self_hash", SELF_TOKEN);
    if let Some(cust) = c.custody()
        && cust.get("signature").is_some()
    {
        let mut cust: Section = cust.clone();
        cust.remove("signature");
        cust.insert("signature", Value::Leaf(Leaf::token_unchecked(SIG_TOKEN)));
        x.set_section(SectionName::Custody, Some(cust));
    }
    print_with(&x, &PrintMode { notes: false }).into_bytes()
}

/// Integrity: the sha256 of [`self_hash_preimage`].
pub fn self_hash(c: &Carry) -> Sha256 {
    digest_of(&self_hash_preimage(c))
}

/// The sha256 of the bytes a self hash covers.
fn digest_of(preimage: &[u8]) -> Sha256 {
    sha256(preimage)
}

/// Freshness (CANON K8 Composite hashes, `lithos.request.v1`): the canonical request bytes,
/// producer id, producer version, profile version and numeric environment.
pub fn request_hash(
    req: &Section,
    producer: &ProducerId,
    env: &NumericEnv,
    profile: ProfileVersion,
) -> Sha256 {
    let obj: BTreeMap<String, CanonValue> = req
        .records()
        .iter()
        .map(|(k, v)| (k.clone(), v.project()))
        .collect();
    let body = canonical_json(&CanonValue::Object(obj));
    sha256(&len_prefixed(&[
        b"lithos.request.v1",
        &body,
        producer.id.as_bytes(),
        producer.version.as_bytes(),
        profile.0.as_bytes(),
        env.0.as_bytes(),
    ]))
}

impl Leaf {
    /// A token leaf with no check (the signature token only).
    pub(crate) fn token_unchecked(text: &str) -> Leaf {
        Leaf::from_parts(LeafClass::Token, text)
    }
}
