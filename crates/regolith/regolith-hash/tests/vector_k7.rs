//! CANON K7 encoding and semantic hash against `vector_k7_01.json` (27 cases), byte for byte.

mod common;

use common::{VECTOR_K7, hex, json, s};
use regolith_hash::{K7_DOMAIN_TAG, Sexp, k7_hash, len_prefixed, sha256};

fn cases() -> Vec<serde_json::Value> {
    let v = json(VECTOR_K7);
    assert_eq!(s(&v, "domain_tag"), K7_DOMAIN_TAG);
    v["cases"].as_array().unwrap().clone()
}

#[test]
fn k7_vector_has_27_cases() {
    assert_eq!(cases().len(), 27);
}

#[test]
fn k7_text_round_trips() {
    for case in cases() {
        let t = s(&case, "sexp");
        let e = Sexp::parse_text(t).unwrap_or_else(|e| panic!("{t}: {e}"));
        assert_eq!(e.to_text(), t);
    }
}

#[test]
fn k7_enc_bytes() {
    for case in cases() {
        let e = Sexp::parse_text(s(&case, "sexp")).unwrap();
        assert_eq!(
            hex(&e.encode()),
            s(&case, "enc_hex"),
            "{}",
            s(&case, "source")
        );
    }
}

#[test]
fn k7_hash_values() {
    for case in cases() {
        let e = Sexp::parse_text(s(&case, "sexp")).unwrap();
        assert_eq!(
            k7_hash(&e).to_prefixed(),
            s(&case, "hash"),
            "{}",
            s(&case, "source")
        );
        // hash = sha256(lp(tag) enc(root)).
        let mut framed = len_prefixed(&[K7_DOMAIN_TAG.as_bytes()]);
        framed.extend(e.encode());
        assert_eq!(sha256(&framed), k7_hash(&e));
    }
}

#[test]
fn k7_equal_and_distinct_pairs() {
    let by_source = |src: &str| {
        let c = cases().into_iter().find(|c| s(c, "source") == src).unwrap();
        k7_hash(&Sexp::parse_text(s(&c, "sexp")).unwrap())
    };
    // Same value, same hash.
    assert_eq!(by_source("0x0F"), by_source("0b0000_1111"));
    assert_eq!(by_source("5ddegC"), by_source("9ddegF"));
    // Nothing folded or reordered.
    assert_ne!(by_source("a + b"), by_source("b + a"));
    assert_ne!(by_source("2 * 50Hz"), by_source("100Hz"));
    assert_ne!(by_source("(a + b) * c"), by_source("a + b * c"));
    assert_ne!(
        by_source("x <= 1V  (also x <= 1000mV)"),
        by_source("x <= 1.001V")
    );
}

#[test]
fn k7_built_tree_matches_text() {
    let built = Sexp::node(
        "range",
        vec![
            Sexp::leaf("op", "..="),
            Sexp::leaf("nil", ""),
            Sexp::node(
                "qty",
                vec![
                    Sexp::leaf("num", "1.5"),
                    Sexp::leaf("dim", "s^1"),
                    Sexp::leaf("kind", "time"),
                ],
            ),
        ],
    );
    let text = "(range (op \"..=\") (nil) (qty (num \"1.5\") (dim \"s^1\") (kind \"time\")))";
    assert_eq!(Sexp::parse_text(text).unwrap(), built);
    assert_eq!(built.to_text(), text);
}
