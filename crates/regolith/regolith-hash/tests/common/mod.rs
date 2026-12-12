//! Shared test helpers: the vectors of record (decision N14-L186) and hex.

#![allow(dead_code)]

use serde_json::Value;

/// `docs/spec/lithos/04_regolith/vectors/vector_01.json`, byte for byte.
pub const VECTOR_01: &str =
    include_str!("../../../../../docs/spec/lithos/04_regolith/vectors/vector_01.json");
/// `docs/spec/lithos/04_regolith/vectors/vector_02_canonical.json`.
pub const VECTOR_02: &str =
    include_str!("../../../../../docs/spec/lithos/04_regolith/vectors/vector_02_canonical.json");
/// `docs/spec/lithos/04_regolith/vectors/vector_k7_01.json`.
pub const VECTOR_K7: &str =
    include_str!("../../../../../docs/spec/lithos/04_regolith/vectors/vector_k7_01.json");

pub fn json(text: &str) -> Value {
    serde_json::from_str(text).expect("vector is JSON")
}

pub fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is a string"))
}

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut o, b| {
        write!(o, "{b:02x}").unwrap();
        o
    })
}

pub fn unhex(h: &str) -> Vec<u8> {
    assert!(h.len().is_multiple_of(2), "odd hex");
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex"))
        .collect()
}
