//! CANON K8 hash rule against `vector_01.json` (IC-HASH; T04 done-when), byte for byte.

mod common;

use common::{VECTOR_01, hex, json, s};
use regolith_hash::{Sha256, k8_hash, len_prefixed};

fn cases() -> Vec<serde_json::Value> {
    json(VECTOR_01)["cases"].as_array().unwrap().clone()
}

fn computed_from(case: &serde_json::Value) -> Vec<Sha256> {
    case["inputs"]["computed_from"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| Sha256::from_hex(h.as_str().unwrap()).unwrap())
        .collect()
}

#[test]
fn vector_01_has_its_two_cases() {
    let names: Vec<String> = cases().iter().map(|c| s(c, "name").to_owned()).collect();
    assert_eq!(names, ["empty_computed_from", "two_computed_from_unsorted"]);
}

#[test]
fn vector_01_parts_a_b_c() {
    for case in cases() {
        let inputs = &case["inputs"];
        let mid = &case["intermediate"];
        assert_eq!(hex(s(inputs, "type_schema").as_bytes()), s(mid, "a_hex"));
        assert_eq!(hex(s(inputs, "canonical_body").as_bytes()), s(mid, "b_hex"));
        let mut cf = computed_from(&case);
        cf.sort();
        let sorted: Vec<String> = cf.iter().map(Sha256::to_hex).collect();
        let want: Vec<&str> = mid["computed_from_sorted"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(sorted, want);
        let c: Vec<u8> = cf.iter().flat_map(|h| h.0).collect();
        assert_eq!(hex(&c), s(mid, "c_hex"));
    }
}

#[test]
fn vector_01_len_prefixed_bytes() {
    for case in cases() {
        let inputs = &case["inputs"];
        let mut cf = computed_from(&case);
        cf.sort();
        let c: Vec<u8> = cf.iter().flat_map(|h| h.0).collect();
        let lp = len_prefixed(&[
            s(inputs, "type_schema").as_bytes(),
            s(inputs, "canonical_body").as_bytes(),
            &c,
        ]);
        assert_eq!(
            hex(&lp),
            s(&case["intermediate"], "len_prefixed_hex"),
            "{}",
            s(&case, "name")
        );
    }
}

#[test]
fn vector_01_k8_hash() {
    for case in cases() {
        let inputs = &case["inputs"];
        let h = k8_hash(
            s(inputs, "type_schema"),
            s(inputs, "canonical_body").as_bytes(),
            &computed_from(&case),
        );
        assert_eq!(h.to_prefixed(), s(&case, "hash"), "{}", s(&case, "name"));
    }
}
