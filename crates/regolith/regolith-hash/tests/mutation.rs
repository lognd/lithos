//! Mutation tests: every single-byte or structural change to a hashed input moves the hash,
//! and every change the rules declare irrelevant does not.

mod common;

use common::{VECTOR_01, VECTOR_02, VECTOR_K7, json, s};
use regolith_hash::{Sexp, Sha256, from_canonical, k7_hash, k8_hash, sha256, to_canonical};

fn v01_case(i: usize) -> (String, Vec<u8>, Vec<Sha256>) {
    let v = json(VECTOR_01);
    let c = &v["cases"][i]["inputs"];
    let cf = c["computed_from"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| Sha256::from_hex(h.as_str().unwrap()).unwrap())
        .collect();
    (
        s(c, "type_schema").to_owned(),
        s(c, "canonical_body").as_bytes().to_vec(),
        cf,
    )
}

#[test]
fn k8_every_bit_of_every_part_matters() {
    let (t, body, cf) = v01_case(1);
    let base = k8_hash(&t, &body, &cf);
    for i in 0..t.len() {
        let mut m = t.clone().into_bytes();
        m[i] ^= 0x01;
        assert_ne!(
            k8_hash(std::str::from_utf8(&m).unwrap(), &body, &cf),
            base,
            "type byte {i}"
        );
    }
    for i in 0..body.len() {
        for bit in 0..8 {
            let mut m = body.clone();
            m[i] ^= 1 << bit;
            assert_ne!(k8_hash(&t, &m, &cf), base, "body byte {i} bit {bit}");
        }
    }
    for j in 0..cf.len() {
        for i in 0..32 {
            let mut m = cf.clone();
            m[j].0[i] ^= 0x80;
            assert_ne!(k8_hash(&t, &body, &m), base, "computed_from {j} byte {i}");
        }
    }
}

#[test]
fn k8_computed_from_order_is_irrelevant_but_membership_is_not() {
    let (t, body, cf) = v01_case(1);
    let base = k8_hash(&t, &body, &cf);
    let mut rev = cf.clone();
    rev.reverse();
    assert_eq!(k8_hash(&t, &body, &rev), base);
    assert_ne!(k8_hash(&t, &body, &cf[..1]), base);
    assert_ne!(k8_hash(&t, &body, &[]), base);
    let mut dup = cf.clone();
    dup.push(cf[0]);
    assert_ne!(k8_hash(&t, &body, &dup), base);
}

#[test]
fn k8_length_prefix_separates_type_and_body() {
    // Moving a byte across the a|b boundary keeps the concatenation and must move the hash.
    let h1 = k8_hash("Register@1", b"{}", &[]);
    assert_ne!(h1, k8_hash("Register@1{", b"}", &[]));
    assert_ne!(h1, k8_hash("Register@", b"1{}", &[]));
}

#[test]
fn k8_length_prefix_separates_body_and_computed_from() {
    // A body that ends in a hash's bytes is not a computed_from entry.
    let x = sha256(b"x");
    let mut b = b"{}".to_vec();
    b.extend_from_slice(&x.0);
    assert_ne!(k8_hash("A@1", &b, &[]), k8_hash("A@1", b"{}", &[x]));
}

fn k7_trees() -> Vec<Sexp> {
    json(VECTOR_K7)["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| Sexp::parse_text(s(c, "sexp")).unwrap())
        .collect()
}

/// Every tree obtained by one local edit of `e`: a changed tag, a changed payload, a dropped or
/// duplicated child, two swapped children, a leaf turned into a one-child node.
fn mutants(e: &Sexp) -> Vec<Sexp> {
    let mut out = Vec::new();
    match e {
        Sexp::Leaf { tag, payload } => {
            out.push(Sexp::leaf(&format!("{tag}x"), payload));
            out.push(Sexp::leaf(tag, &format!("{payload}x")));
            out.push(Sexp::leaf(tag, &format!("x{payload}")));
            if !payload.is_empty() {
                out.push(Sexp::leaf(tag, &payload[..payload.len() - 1]));
            }
            out.push(Sexp::node(tag, vec![Sexp::leaf("tok", payload)]));
            out.push(Sexp::node(tag, vec![]));
        }
        Sexp::Node { tag, children } => {
            out.push(Sexp::node(&format!("{tag}x"), children.clone()));
            out.push(Sexp::leaf(tag, ""));
            for i in 0..children.len() {
                let mut c = children.clone();
                c.remove(i);
                out.push(Sexp::node(tag, c));
                let mut c = children.clone();
                c.insert(i, children[i].clone());
                out.push(Sexp::node(tag, c));
                for m in mutants(&children[i]) {
                    let mut c = children.clone();
                    c[i] = m;
                    out.push(Sexp::node(tag, c));
                }
            }
            for i in 1..children.len() {
                if children[i - 1] != children[i] {
                    let mut c = children.clone();
                    c.swap(i - 1, i);
                    out.push(Sexp::node(tag, c));
                }
            }
        }
    }
    out
}

#[test]
fn k7_every_local_edit_moves_the_hash() {
    let mut n = 0;
    for e in k7_trees() {
        let base = k7_hash(&e);
        for m in mutants(&e) {
            assert_ne!(m, e);
            assert_ne!(k7_hash(&m), base, "{} -> {}", e.to_text(), m.to_text());
            n += 1;
        }
    }
    assert!(n > 900, "only {n} mutants");
}

#[test]
fn k7_domain_tag_matters() {
    let e = Sexp::leaf("kw", "true");
    assert_ne!(k7_hash(&e), sha256(&e.encode()));
}

#[test]
fn k7_text_refuses_malformed() {
    for bad in [
        "",
        "(",
        "()",
        "(num)",
        "(num \"1\" \"2\")",
        "(num (kw \"true\"))",
        "(bin \"x\")",
        "(str \"abc)",
        "(str \"a\\q\")",
        "(kw \"true\") ",
        " (kw \"true\")",
        "(kw  \"true\")",
        "(kw \"true\")(kw \"true\")",
        "(un (op \"-\")(path \"x\"))",
    ] {
        assert!(Sexp::parse_text(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn cn_mutations_of_every_published_spelling_are_refused() {
    let v = json(VECTOR_02);
    for case in v["number"].as_array().unwrap() {
        let c = s(case, "canonical");
        let x = from_canonical(c).unwrap();
        let mut edits = vec![
            format!("+{c}"),
            format!("0{c}"),
            format!("{c} "),
            format!(" {c}"),
            format!("{c}_"),
            format!("{c}e0"),
            c.replace("*pi^", "*pi^+"),
            c.replace("*pi^", "*pi^0"),
            c.replace("*pi^", " * pi^"),
        ];
        if c.contains('.') && !c.contains('*') {
            edits.push(format!("{c}0"));
        }
        if !c.contains('/') && !c.contains('.') && c != "0" {
            let (m, rest) = c.split_once('*').map_or((c, ""), |(m, r)| (m, r));
            edits.push(format!(
                "{m}/1{}",
                if rest.is_empty() {
                    String::new()
                } else {
                    format!("*{rest}")
                }
            ));
        }
        if c.contains('/') {
            let (num, rest) = c.split_once('/').unwrap();
            let den: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let tail = &rest[den.len()..];
            edits.push(format!("{num}0/{den}0{tail}"));
        }
        if !c.contains("*pi^") && c != "0" {
            edits.push(format!("{c}*pi^0"));
        }
        for e in edits {
            if e == c {
                continue;
            }
            if let Ok(y) = from_canonical(&e) {
                panic!("{e:?} accepted as {} (from {c:?}, {x:?})", to_canonical(&y));
            }
        }
    }
}
