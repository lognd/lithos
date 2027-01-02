//! Integrity (tamper refusal), freshness, `request_hash` and the read check.

mod common;

use common::{PROFILES, base_text, p, sealed};
use regolith_carry::{
    Freshness, Integrity, KindRegistry, Lock, NumericEnv, PROFILE_V1, ProducerId, Section,
    StaleReason, Value, freshness, freshness_of, hash, integrity, integrity_of_bytes, read_check,
    request_hash, self_hash,
};
use regolith_hash::Sha256;

fn codes(ds: &[regolith_diag::Diagnostic]) -> Vec<String> {
    ds.iter().map(|d| d.code().to_string()).collect()
}

#[test]
fn a_sealed_carry_is_intact() {
    let c = p(&sealed(&base_text())).expect("parses");
    assert_eq!(integrity(&c), Integrity::Intact);
}

#[test]
fn a_hand_edited_value_is_refused() {
    let t = sealed(&base_text()).replace("gain: 1/3", "gain: 0.25");
    let c = p(&t).expect("still well-formed");
    assert_eq!(integrity(&c), Integrity::HandEdited);
    let ds = read_check(&c, None, &Lock::default());
    assert!(
        codes(&ds).contains(&"R26004".to_owned()),
        "{:?}",
        codes(&ds)
    );
}

#[test]
fn an_edit_that_recomputes_self_hash_but_not_hash_is_refused() {
    let t = sealed(&base_text()).replace("gain: 1/3", "gain: 0.25");
    let mut c = p(&t).expect("parses");
    let s = self_hash(&c);
    c.header_mut().set("self_hash", &s.to_prefixed());
    assert_eq!(integrity(&c), Integrity::HandEdited);
}

#[test]
fn a_header_edit_is_refused() {
    let t = sealed(&base_text()).replace("posture: model_derived", "posture: proved");
    assert_eq!(integrity(&p(&t).expect("parses")), Integrity::HandEdited);
}

#[test]
fn an_edited_hash_field_is_refused() {
    let t = sealed(&base_text());
    let c = p(&t).expect("parses");
    let h = hash(&c).to_prefixed();
    let forged = t.replace(
        &format!("hash: {h}"),
        &format!("hash: sha256:{}", "1".repeat(64)),
    );
    assert_eq!(
        integrity(&p(&forged).expect("parses")),
        Integrity::HandEdited
    );
}

#[test]
fn a_notes_edit_leaves_the_carry_intact() {
    let t = sealed(&base_text()).replace("host: \"ci-7\"", "host: \"ci-99\"");
    assert_eq!(integrity(&p(&t).expect("parses")), Integrity::Intact);
}

#[test]
fn malformed_bytes_are_malformed() {
    let t = sealed(&base_text()).replace("gain: 1/3", "gain: 0.50");
    assert_eq!(
        integrity_of_bytes(t.as_bytes(), KindRegistry::builtin(), PROFILES),
        Integrity::Malformed
    );
}

#[test]
fn well_formed_bytes_are_intact() {
    let ok = sealed(&base_text());
    assert_eq!(
        integrity_of_bytes(ok.as_bytes(), KindRegistry::builtin(), PROFILES),
        Integrity::Intact
    );
}

#[test]
fn request_hash_matches_the_composite_vector() {
    let v: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../conformance/lithos/hash/composite_vector_01.json"
    ))
    .expect("json");
    let mut req = Section::new();
    req.insert("corner", Value::parse("wc").expect("leaf"));
    req.insert("subject", Value::parse("cuprite:esc_a.i_a").expect("leaf"));
    req.insert("temp", Value::parse("25").expect("leaf"));
    let h = request_hash(
        &req,
        &ProducerId::new("cup", "0.1.0"),
        &NumericEnv::new("exact-rational/dyadic256"),
        PROFILE_V1,
    );
    assert_eq!(
        h.to_hex(),
        v["cases"]["request"]["hash"].as_str().expect("hash")
    );
}

fn fresh_carry() -> (regolith_carry::Carry, Sha256) {
    // seal with the true request hash
    let c0 = p(&base_text()).expect("parses");
    let rh = c0.recompute_request_hash(PROFILE_V1).expect("value carry");
    let t = base_text().replacen(
        &format!("request_hash: sha256:{}", common::Z),
        &format!("request_hash: {}", rh.to_prefixed()),
        1,
    );
    (p(&sealed(&t)).expect("parses"), rh)
}

#[test]
fn freshness_fresh_stale_orphaned() {
    let (c, rh) = fresh_carry();
    let lock = Lock::default();
    assert_eq!(freshness(&c, rh, &lock), Freshness::Fresh);
    let other = regolith_hash::sha256(b"other");
    match freshness(&c, other, &lock) {
        Freshness::Stale(rs) => assert!(matches!(rs[0], StaleReason::RequestChanged { .. })),
        f => panic!("{f:?}"),
    }
    assert_eq!(freshness_of(&c, None, &lock), Freshness::Orphaned);
    assert!(codes(&read_check(&c, Some(rh), &lock)).is_empty());
    assert_eq!(codes(&read_check(&c, Some(other), &lock)), vec!["R26005"]);
    assert_eq!(codes(&read_check(&c, None, &lock)), vec!["R26003"]);
}

#[test]
fn a_locked_carry_at_another_hash_is_stale() {
    let (c, rh) = fresh_carry();
    let h = hash(&c);
    let at = |hex: &str| {
        let text = format!(
            "lithos-lock 1\n[locked]\ncarry quartzite:esc.t_sample sha256:{hex}\n[packages]\n[engines]\n[store]\n[refdes]\n[computed]\n"
        );
        Lock::parse(text.as_bytes()).expect("lock parses")
    };
    assert_eq!(freshness(&c, rh, &at(&h.to_hex())), Freshness::Fresh);
    match freshness(&c, rh, &at(&"2".repeat(64))) {
        Freshness::Stale(rs) => assert!(matches!(rs[0], StaleReason::LockedAt { .. })),
        f => panic!("{f:?}"),
    }
}

#[test]
fn a_failed_carry_reports_r26007() {
    let (c, rh) = fresh_carry();
    let t = String::from_utf8(regolith_carry::print(&c))
        .expect("utf8")
        .replace("status: ok", "status: failed");
    let c = p(&sealed(&t)).expect("parses");
    assert_eq!(
        codes(&read_check(&c, Some(rh), &Lock::default())),
        vec!["R26007"]
    );
}

#[test]
fn computed_from_is_optional_at_parse() {
    // accepted by parse; the ledger join refuses it (R26337 computed_from_missing, not here)
    let t = sealed(&base_text().replace("computed_from: []\n", ""));
    let c = p(&t).expect("accepted");
    assert!(c.envelope().computed_from.is_none());
}
