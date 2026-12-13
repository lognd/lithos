//! `conformance/lithos/hash/vector_02_canonical.json`, body part: `canonical_body` and the K8 hash.

mod common;

use common::{PROFILES, Z};
use regolith_carry::{KindRegistry, canonical_body, hash, parse, print};

fn vector() -> serde_json::Value {
    let text = include_str!("../../../../conformance/lithos/hash/vector_02_canonical.json");
    serde_json::from_str(text).expect("vector json")
}

fn carry_text(v: &serde_json::Value) -> String {
    v["body"]["carry_text_lf"]
        .as_str()
        .expect("text")
        .replace("@@HASH@@", Z)
        .replace("@@LITHOS_SELF@@", Z)
}

fn parse_ok(text: &str) -> regolith_carry::Carry {
    parse(text.as_bytes(), KindRegistry::builtin(), PROFILES).expect("vector carry parses")
}

#[test]
fn canonical_body_matches_the_vector_bytes() {
    let v = vector();
    let c = parse_ok(&carry_text(&v));
    let body = canonical_body(&c);
    assert_eq!(
        String::from_utf8(body).expect("utf8"),
        v["body"]["canonical_body_utf8"]
            .as_str()
            .expect("utf8 field")
    );
}

#[test]
fn hash_with_empty_computed_from_matches() {
    let v = vector();
    let c = parse_ok(&carry_text(&v));
    assert_eq!(
        hash(&c).to_prefixed(),
        v["body"]["hash_empty_computed_from"]
            .as_str()
            .expect("hash")
    );
}

#[test]
fn hash_with_two_unsorted_computed_from_matches() {
    let v = vector();
    let hs: Vec<&str> = v["body"]["computed_from_unsorted"]
        .as_array()
        .expect("list")
        .iter()
        .map(|x| x.as_str().expect("hex"))
        .collect();
    // ids sorted by bytes; the hashes in the opposite raw order, so the K8 sort is exercised.
    let list = format!(
        "computed_from: [a.x@sha256:{}, b.x@sha256:{}]",
        hs[0], hs[1]
    );
    let text = carry_text(&v).replace("computed_from: []", &list);
    let c = parse_ok(&text);
    assert_eq!(
        hash(&c).to_prefixed(),
        v["body"]["hash_two_computed_from"].as_str().expect("hash")
    );
}

#[test]
fn a_value_edit_moves_the_hash_and_a_notes_edit_does_not() {
    let v = vector();
    let base = carry_text(&v);
    let ratio = parse_ok(&base.replace("ratio: 0.5", "ratio: 0.25"));
    assert_eq!(
        hash(&ratio).to_prefixed(),
        v["body"]["variant_ratio_0.25_hash"].as_str().expect("hash")
    );
    let notes = parse_ok(&base.replace("host: \"ci-7\"", "host: \"ci-8\""));
    assert_eq!(
        hash(&notes).to_prefixed(),
        v["body"]["variant_notes_edit_hash"].as_str().expect("hash")
    );
}

#[test]
fn the_vector_text_prints_back_byte_for_byte() {
    let v = vector();
    let text = carry_text(&v);
    let c = parse_ok(&text);
    assert_eq!(String::from_utf8(print(&c)).expect("utf8"), text);
}
