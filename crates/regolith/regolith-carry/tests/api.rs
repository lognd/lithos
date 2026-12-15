//! The builder and accessor surface: a carry built in code prints, parses back and is intact.

mod common;

use common::p;
use regolith_carry::{
    AcceptError, Carry, CarryRef, Envelope, Header, Integrity, KindRegistry, LeafClass, Refusal,
    Section, SectionName, Value, integrity, print, unquote,
};
use regolith_hash::sha256;

fn built() -> Carry {
    let mut h = Header::new();
    // inserted out of order on purpose: `set` places each line at its fixed position
    h.set("status", "ok");
    h.set("kind", "Register@1");
    h.set("role", "value");
    h.set("subject", "quartzite:esc.t_sample");
    h.set("origin", "derived");
    h.set("posture", "model_derived");
    h.set("claim_mode", "solves");
    h.set("producer", "quartzite 0.1.0");
    h.set("request_hash", &sha256(b"req").to_prefixed());
    h.set(
        "computed_from",
        "ignored: envelope fields go through envelope_mut",
    );
    assert_eq!(h.get("computed_from"), None);
    assert_eq!(h.lines()[0].0, "kind");
    let mut c = Carry::new(h, Envelope::default());
    c.envelope_mut().computed_from = Some(vec![CarryRef {
        id: "cuprite:esc_a.board_netlist".to_owned(),
        hash: sha256(b"netlist"),
        fields: None,
    }]);
    let mut values = Section::new();
    values.insert("t_sample", Value::leaf("0.0000015s").expect("leaf"));
    values.insert(
        "trace",
        Value::parse(&format!(
            "{{ bytes: 183004, sha256: {}, uri: \"file:///s/x\" }}",
            sha256(b"blob").to_prefixed()
        ))
        .expect("map"),
    );
    c.set_section(SectionName::Values, Some(values));
    c.set_section(SectionName::Claims, Some(Section::new()));
    c.set_notes(Some(vec!["host: \"ci-1\"".to_owned()]));
    c.seal();
    c
}

#[test]
fn a_built_carry_round_trips_and_is_intact() {
    let c = built();
    let text = String::from_utf8(print(&c)).expect("utf8");
    let back = p(&text).expect("accepted");
    assert_eq!(back, c);
    assert_eq!(integrity(&back), Integrity::Intact);
    assert_eq!(back.kind(), "Register@1");
    assert_eq!(back.subject(), "quartzite:esc.t_sample");
    assert_eq!(back.role(), "value");
    assert!(
        back.section(SectionName::Claims).is_none(),
        "an empty section is cleared"
    );
    assert_eq!(back.notes().expect("notes"), ["host: \"ci-1\"".to_owned()]);
    assert!(back.request().is_none());
    let v = back.values().expect("values");
    assert_eq!(v.len(), 2);
    assert!(!v.is_empty());
    assert_eq!(v.iter().count(), 2);
}

#[test]
fn value_accessors() {
    let c = built();
    let v = c.values().expect("values");
    let t = v.get("t_sample").and_then(Value::as_leaf).expect("leaf");
    assert_eq!(t.class(), LeafClass::Quantity);
    assert_eq!(t.text(), "0.0000015s");
    let blob = v
        .get("trace")
        .expect("trace")
        .as_blob_ref()
        .expect("blob ref");
    assert_eq!(blob.bytes, 183_004);
    assert_eq!(blob.sha256, sha256(b"blob"));
    assert_eq!(blob.uri.expect("uri").as_str(), "file:///s/x");
    assert!(v.get("trace").expect("trace").as_map().is_some());
    assert!(v.get("t_sample").expect("x").as_blob_ref().is_none());
    assert!(Value::leaf("[a]").is_err());
    for (text, class) in [
        ("1/3", LeafClass::Number),
        ("0V..=1V", LeafClass::Interval),
        ("enclosure 0V..=1V", LeafClass::Enclosure),
        ("0x0f", LeafClass::Bits),
        ("2026-01-02", LeafClass::Date),
        ("\"a b\"", LeafClass::Str),
        (".pad", LeafClass::Token),
        ("refuted(0.022A)", LeafClass::Call),
    ] {
        assert_eq!(
            Value::leaf(text)
                .expect(text)
                .as_leaf()
                .expect("leaf")
                .class(),
            class,
            "{text}"
        );
    }
    assert_eq!(unquote("\"a\\\"b\\n\""), Some("a\"b\n".to_owned()));
    assert_eq!(unquote("\"a\\qb\""), None);
}

#[test]
fn refusal_codes_and_slugs() {
    let e: AcceptError = Value::parse("0.50").expect_err("not CN");
    assert_eq!(e.refusal, Refusal::NumberNotExact);
    assert_eq!(e.code().to_string(), "R00805");
    assert_eq!(e.slug(), "number_not_exact");
    assert_eq!(e.to_diag().code().to_string(), "R00805");
    assert_eq!(
        Refusal::EnclosureMalformed.code_text(),
        ("R00806", "enclosure_malformed")
    );
    assert!(e.to_string().starts_with("R00805 number_not_exact"));
}

#[test]
fn registry_rows() {
    let r = KindRegistry::builtin();
    assert!(r.rows().count() >= 70);
    let row = r.lookup("Fit@1").expect("fit");
    assert_eq!(row.table(), "A");
    assert_eq!(row.card(), "COORD-REG-fit");
    assert_eq!(row.schema(), "Fit@1");
    assert_eq!(row.type_name(), "Fit");
    assert_eq!(row.version(), 1);
    assert!(row.owner().contains("feldspar-stats"));
    assert!(r.rows().all(|k| !k.names().is_empty()));
}

#[test]
fn an_instance_index_is_part_of_a_key_and_of_a_token() {
    let text = "{ q[0]: q[0].d, q[10]: cuprite:esc_a.part_temp.q[10] }";
    let v = Value::parse(text).expect("an indexed instance path");
    assert_eq!(v.print(), text);
    for bad in [
        "{ q[]: 1 }",
        "{ q[x]: 1 }",
        "{ q[01]: 1 }",
        "{ [0]: 1 }",
        "{ q[0]x: 1 }",
    ] {
        assert!(Value::parse(bad).is_err(), "{bad}");
    }
    assert!(Value::leaf("q[01].d").is_err());
}
