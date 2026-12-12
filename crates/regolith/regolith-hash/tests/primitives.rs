//! SHA-256 (FIPS 180-4 examples), hex spelling, `len_prefixed`, JCS (RFC 8785) and CN edges.

mod common;

use std::collections::BTreeMap;

use common::hex;
use regolith_hash::{
    CanonValue, Sha256, canonical_json, from_canonical, len_prefixed, sha256, to_canonical,
};
use regolith_num::Exact;

#[test]
fn sha256_fips_examples() {
    assert_eq!(
        sha256(b"").to_hex(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc").to_hex(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq").to_hex(),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256(&vec![b'a'; 1_000_000]).to_hex(),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn sha256_padding_boundaries() {
    // 55, 56, 63, 64 and 65 bytes straddle the one-block/two-block padding edge.
    let want = [
        (
            55,
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
        ),
        (
            56,
            "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
        ),
        (
            63,
            "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
        ),
        (
            64,
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
        ),
        (
            65,
            "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
        ),
    ];
    for (n, h) in want {
        assert_eq!(sha256(&vec![b'a'; n]).to_hex(), h, "len {n}");
    }
}

#[test]
fn hex_spelling() {
    let h = sha256(b"abc");
    assert_eq!(h.to_prefixed(), format!("sha256:{}", h.to_hex()));
    assert_eq!(Sha256::from_hex(&h.to_hex()).unwrap(), h);
    assert_eq!(Sha256::from_hex(&h.to_prefixed()).unwrap(), h);
    assert_eq!(format!("{h}"), h.to_prefixed());
    for bad in [
        "",
        "abc",
        &h.to_hex().to_uppercase(),
        &h.to_hex()[1..],
        &format!("{}0", h.to_hex()),
        &format!("sha1:{}", h.to_hex()),
        &h.to_hex().replace('b', "g"),
    ] {
        assert!(Sha256::from_hex(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn len_prefixed_frames_each_part() {
    assert_eq!(hex(&len_prefixed(&[])), "");
    assert_eq!(hex(&len_prefixed(&[b""])), "0000000000000000");
    assert_eq!(
        hex(&len_prefixed(&[b"ab", b"c"])),
        "02000000000000006162010000000000000063"
    );
}

fn st(s: &str) -> CanonValue {
    CanonValue::String(s.to_owned())
}

fn obj(kv: &[(&str, CanonValue)]) -> CanonValue {
    CanonValue::Object(
        kv.iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn j(v: &CanonValue) -> String {
    String::from_utf8(canonical_json(v)).unwrap()
}

#[test]
fn jcs_shapes() {
    assert_eq!(j(&obj(&[])), "{}");
    assert_eq!(j(&CanonValue::Array(vec![])), "[]");
    assert_eq!(j(&st("")), "\"\"");
    let v = obj(&[
        ("b", CanonValue::Array(vec![st("2"), st("1")])),
        ("a", obj(&[("z", st("1")), ("y", st("0.5"))])),
    ]);
    assert_eq!(j(&v), r#"{"a":{"y":"0.5","z":"1"},"b":["2","1"]}"#);
}

#[test]
fn jcs_string_escapes() {
    // RFC 8785 3.2.2.2: short escapes, other controls as lower-case \u00xx, the rest literal.
    let s = "\"\\/\u{8}\u{c}\n\r\t\u{0}\u{1f}\u{7f}\u{e9}\u{2028}\u{1f600}";
    let want = "\"\\\"\\\\/\\b\\f\\n\\r\\t\\u0000\\u001f\u{7f}\u{e9}\u{2028}\u{1f600}\"";
    assert_eq!(j(&st(s)), want);
}

#[test]
fn jcs_key_order_is_utf16() {
    // U+FB01 sorts after U+1F600 in UTF-8 bytes but before it in UTF-16 code units.
    let v = obj(&[
        ("\u{1f600}", st("1")),
        ("\u{fb01}", st("2")),
        ("a", st("0")),
    ]);
    assert_eq!(
        j(&v),
        "{\"a\":\"0\",\"\u{1f600}\":\"1\",\"\u{fb01}\":\"2\"}"
    );
}

#[test]
fn jcs_never_emits_numbers() {
    let out = j(&obj(&[
        ("n", st("100")),
        ("t", st("true")),
        ("z", st("null")),
    ]));
    assert_eq!(out, r#"{"n":"100","t":"true","z":"null"}"#);
}

#[test]
fn cn_round_trip_property() {
    let mut xs = Vec::new();
    for p in -40i64..=40 {
        for q in 1i64..=40 {
            for k in [-3i16, -1, 0, 1, 2] {
                xs.push(
                    Exact::ratio(p, q)
                        .unwrap()
                        .checked_mul(&Exact::pi(k))
                        .unwrap(),
                );
            }
        }
    }
    for x in xs {
        let t = to_canonical(&x);
        assert_eq!(from_canonical(&t).unwrap(), x, "{t}");
        assert_eq!(to_canonical(&from_canonical(&t).unwrap()), t);
    }
}

#[test]
fn cn_large_and_plain() {
    let big = "123456789012345678901234567890123456789";
    assert_eq!(to_canonical(&from_canonical(big).unwrap()), big);
    assert_eq!(to_canonical(&Exact::ratio(-7, 1).unwrap()), "-7");
    assert_eq!(to_canonical(&Exact::ratio(1, 80).unwrap()), "0.0125");
}

#[test]
fn cn_pi_power_limits() {
    let x = from_canonical("-1/3*pi^-32768").unwrap();
    assert_eq!(x.pi_pow(), -32768);
    assert!(from_canonical("1*pi^32768").is_err());
    assert_eq!(to_canonical(&x), "-1/3*pi^-32768");
}

#[test]
fn cn_reader_exhaustive_short_strings() {
    // Every string of length <= 4 over the CN alphabet: no panic, and every accepted string is
    // its own canonical spelling (the bijection of CANON K8 CN).
    let alphabet: Vec<char> = "0123456789-./*pi^+e_ ".chars().collect();
    let mut frontier = vec![String::new()];
    let mut accepted = 0;
    for _ in 0..4 {
        let mut next = Vec::new();
        for s in &frontier {
            for &c in &alphabet {
                let t = format!("{s}{c}");
                if let Ok(x) = from_canonical(&t) {
                    assert_eq!(to_canonical(&x), t);
                    accepted += 1;
                }
                next.push(t);
            }
        }
        frontier = next;
    }
    // 0..9, 10..99 (90), 100..999 (900), 1000..9999 (9000); 1..99 and 1..9 negated;
    // d/d lowest terms with d > 1 and the decimal not existing; 0.d, d.d, -0.d forms.
    assert!(accepted > 10_000, "{accepted}");
}
