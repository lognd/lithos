//! CANON K8 CN accept/refuse lists and the PJ body of `vector_02_canonical.json`, byte for byte.
//!
//! The `.lart` reader of record is `regolith-carry` (IC-CARRY). The projector below is a test
//! fixture only: it reads the canonical file layout of CANON K8 (records, `{ }` maps, `[ ]`
//! lists, leaves kept as their text) into `CanonValue` so the published body is reproduced from
//! the carry text rather than copied.

mod common;

use std::collections::BTreeMap;

use common::{VECTOR_02, hex, json, s};
use regolith_hash::{
    CanonValue, Sha256, canonical_json, from_canonical, k8_hash, sha256, to_canonical,
};
use regolith_num::Exact;

fn exact(p: &str, q: &str, k: i16) -> Exact {
    Exact::from_decimal(p)
        .unwrap()
        .checked_div(&Exact::from_decimal(q).unwrap())
        .unwrap()
        .checked_mul(&Exact::pi(k))
        .unwrap()
}

#[test]
fn cn_number_list_prints_and_reads() {
    let v = json(VECTOR_02);
    let list = v["number"].as_array().unwrap();
    assert_eq!(list.len(), 23);
    for case in list {
        let k = i16::try_from(case["pi_pow"].as_i64().unwrap()).unwrap();
        let x = exact(s(case, "p"), s(case, "q"), k);
        let want = s(case, "canonical");
        assert_eq!(to_canonical(&x), want, "{}", s(case, "note"));
        assert_eq!(from_canonical(want).unwrap(), x, "{}", s(case, "note"));
    }
}

#[test]
fn cn_refused_list() {
    let v = json(VECTOR_02);
    let list = v["number_refused"].as_array().unwrap();
    assert_eq!(list.len(), 24);
    for bad in list {
        let bad = bad.as_str().unwrap();
        assert!(from_canonical(bad).is_err(), "{bad:?} must be refused");
    }
}

// ---- test-only projector of the canonical `.lart` layout ----

/// Header fields outside `canonical_body` (hash fields and the envelope).
const HEADER_DROPPED: [&str; 5] = [
    "hash",
    "self_hash",
    "computed_from",
    "inputs",
    "captured_by",
];

struct Cur<'a> {
    b: &'a [u8],
    i: usize,
}

impl Cur<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn eat(&mut self, lit: &str) {
        assert!(
            self.b[self.i..].starts_with(lit.as_bytes()),
            "expected {lit:?} at {}",
            self.i
        );
        self.i += lit.len();
    }
    fn value(&mut self, nested: bool) -> CanonValue {
        match self.peek() {
            Some(b'{') => {
                let mut m = BTreeMap::new();
                if self.b[self.i..].starts_with(b"{}") {
                    self.i += 2;
                    return CanonValue::Object(m);
                }
                self.eat("{ ");
                loop {
                    let start = self.i;
                    while self.peek() != Some(b':') {
                        self.i += 1;
                    }
                    let k = String::from_utf8(self.b[start..self.i].to_vec()).unwrap();
                    self.eat(": ");
                    let v = self.value(true);
                    assert!(m.insert(k, v).is_none(), "duplicate key");
                    if self.peek() == Some(b',') {
                        self.eat(", ");
                    } else {
                        self.eat(" }");
                        return CanonValue::Object(m);
                    }
                }
            }
            Some(b'[') => {
                self.eat("[");
                let mut a = Vec::new();
                if self.peek() == Some(b']') {
                    self.i += 1;
                    return CanonValue::Array(a);
                }
                loop {
                    a.push(self.value(true));
                    if self.peek() == Some(b',') {
                        self.eat(", ");
                    } else {
                        self.eat("]");
                        return CanonValue::Array(a);
                    }
                }
            }
            _ => self.leaf(nested),
        }
    }
    fn leaf(&mut self, nested: bool) -> CanonValue {
        let start = self.i;
        let (mut in_str, mut depth) = (false, 0u32);
        while let Some(c) = self.peek() {
            if in_str {
                if c == b'\\' {
                    self.i += 1;
                } else if c == b'"' {
                    in_str = false;
                }
            } else if c == b'"' {
                in_str = true;
            } else if c == b'(' {
                depth += 1;
            } else if c == b')' {
                depth -= 1;
            } else if nested && depth == 0 && matches!(c, b',' | b']' | b'}') {
                break;
            }
            self.i += 1;
        }
        let text = std::str::from_utf8(&self.b[start..self.i]).unwrap();
        // The space before a closing ` }` belongs to the map, not the leaf.
        let text = text.strip_suffix(' ').unwrap_or(text);
        if text.len() < self.i - start {
            self.i -= 1;
        }
        CanonValue::String(text.to_owned())
    }
}

fn project(carry: &str) -> CanonValue {
    let mut lines = carry.strip_suffix('\n').unwrap().split('\n');
    assert_eq!(lines.next(), Some("lart 1"));
    let mut top = BTreeMap::new();
    let mut header = BTreeMap::new();
    let mut section: Option<(String, BTreeMap<String, CanonValue>)> = None;
    let flush = |sec: Option<(String, BTreeMap<String, CanonValue>)>,
                 top: &mut BTreeMap<String, CanonValue>| {
        if let Some((name, recs)) = sec
            && name != "notes"
        {
            top.insert(name, CanonValue::Object(recs));
        }
    };
    for line in lines {
        if let Some(name) = line.strip_prefix("---") {
            flush(section.take(), &mut top);
            section = Some((name.to_owned(), BTreeMap::new()));
            continue;
        }
        let (k, v) = line.split_once(": ").unwrap();
        match section.as_mut() {
            None => {
                if !HEADER_DROPPED.contains(&k) {
                    header.insert(k.to_owned(), CanonValue::String(v.to_owned()));
                }
            }
            Some((_, recs)) => {
                let mut cur = Cur {
                    b: v.as_bytes(),
                    i: 0,
                };
                let val = cur.value(false);
                assert_eq!(cur.i, v.len(), "trailing text in record {k}");
                recs.insert(k.to_owned(), val);
            }
        }
    }
    flush(section.take(), &mut top);
    top.insert("header".to_owned(), CanonValue::Object(header));
    CanonValue::Object(top)
}

fn body() -> serde_json::Value {
    json(VECTOR_02)["body"].clone()
}

fn cf(list: &serde_json::Value) -> Vec<Sha256> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|h| Sha256::from_hex(h.as_str().unwrap()).unwrap())
        .collect()
}

#[test]
fn body_canonical_bytes() {
    let b = body();
    let got = canonical_json(&project(s(&b, "carry_text_lf")));
    assert_eq!(
        String::from_utf8(got.clone()).unwrap(),
        s(&b, "canonical_body_utf8")
    );
    assert_eq!(hex(&got), s(&b, "canonical_body_hex"));
    assert_eq!(sha256(&got).to_hex(), s(&b, "canonical_body_sha256"));
}

#[test]
fn body_number_leaves_are_cn() {
    let b = body();
    let CanonValue::Object(top) = project(s(&b, "carry_text_lf")) else {
        panic!()
    };
    let CanonValue::Object(values) = &top["values"] else {
        panic!()
    };
    for key in ["gain", "ratio"] {
        let CanonValue::String(t) = &values[key] else {
            panic!()
        };
        assert_eq!(&to_canonical(&from_canonical(t).unwrap()), t);
    }
}

#[test]
fn body_k8_hashes() {
    let b = body();
    let text = s(&b, "carry_text_lf");
    let canon = canonical_json(&project(text));
    assert_eq!(
        k8_hash("Register@1", &canon, &[]).to_prefixed(),
        s(&b, "hash_empty_computed_from")
    );
    let two = cf(&b["computed_from_unsorted"]);
    assert_eq!(
        k8_hash("Register@1", &canon, &two).to_prefixed(),
        s(&b, "hash_two_computed_from")
    );
}

#[test]
fn body_variants() {
    let b = body();
    let text = s(&b, "carry_text_lf");
    let ratio = text.replace("ratio: 0.5\n", "ratio: 0.25\n");
    assert_ne!(ratio, text);
    let h = k8_hash("Register@1", &canonical_json(&project(&ratio)), &[]);
    assert_eq!(h.to_prefixed(), s(&b, "variant_ratio_0.25_hash"));
    let notes = text.replace("host: \"ci-7\"\n", "host: \"ci-8\"\n");
    assert_ne!(notes, text);
    let h = k8_hash("Register@1", &canonical_json(&project(&notes)), &[]);
    assert_eq!(h.to_prefixed(), s(&b, "variant_notes_edit_hash"));
    assert_eq!(
        s(&b, "variant_notes_edit_hash"),
        s(&b, "hash_empty_computed_from")
    );
}
