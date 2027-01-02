//! The acceptance matrix of `parse`: unit exits for `R00801`..`R00813` and `R26002`.

mod common;

use common::{base_text, code_of, p, sealed};
use regolith_carry::{
    KindRegistry, OperatorKey, check_platform_scope, check_signature, parse, print,
};
use regolith_diag::Registry;

#[test]
fn the_base_fixture_is_accepted_and_round_trips() {
    let t = sealed(&base_text());
    let c = p(&t).expect("accepted");
    assert_eq!(String::from_utf8(print(&c)).expect("utf8"), t);
}

#[test]
fn r00801_format_version_unsupported() {
    assert_eq!(
        code_of(&base_text().replacen("lart 1", "lart 2", 1)),
        "R00801"
    );
    assert_eq!(code_of(&base_text().replacen("lart 1\n", "", 1)), "R00801");
}

#[test]
fn r00802_header_order_invalid() {
    let t = base_text();
    // out of order
    let swapped = t.replace(
        "subject: quartzite:esc.t_sample\nrole: value\n",
        "role: value\nsubject: quartzite:esc.t_sample\n",
    );
    assert_eq!(code_of(&swapped), "R00802");
    // repeated
    assert_eq!(
        code_of(&t.replace("status: ok\n", "status: ok\nstatus: ok\n")),
        "R00802"
    );
    // missing a field the role uses
    assert_eq!(
        code_of(&t.replace("posture: model_derived\n", "")),
        "R00802"
    );
    // a field the role does not use: an intent carry with a producer
    let intent = t
        .replace("kind: Register@1", "kind: Plant@1")
        .replace("role: value", "role: intent");
    assert_eq!(code_of(&intent), "R00802");
    // unknown header key
    assert_eq!(
        code_of(&t.replace("status: ok\n", "status: ok\ncolour: red\n")),
        "R00802"
    );
    // `inputs` on a value carry
    assert_eq!(
        code_of(&t.replace("computed_from: []\n", "computed_from: []\ninputs: []\n")),
        "R00802"
    );
}

#[test]
fn r00803_kind_unregistered() {
    assert_eq!(
        code_of(&base_text().replace("Register@1", "Frobnicator@1")),
        "R00803"
    );
    assert_eq!(
        code_of(&base_text().replace("Register@1", "Register")),
        "R00803"
    );
    assert!(KindRegistry::builtin().lookup("Nope@3").is_err());
}

#[test]
fn r26002_registry_mismatch() {
    // a registered type at a schema version the registry does not hold
    assert_eq!(
        code_of(&base_text().replace("Register@1", "Register@2")),
        "R26002"
    );
    // a role other than the registry's role
    let t = base_text().replace("kind: Register@1", "kind: Proof@1");
    assert_eq!(code_of(&t), "R26002");
}

#[test]
fn r00804_record_order_invalid() {
    let t = base_text();
    // unsorted records
    assert_eq!(
        code_of(&t.replace(
            "gain: 1/3\nt_sample: 0.0000015s\n",
            "t_sample: 0.0000015s\ngain: 1/3\n"
        )),
        "R00804"
    );
    // repeated record
    assert_eq!(
        code_of(&t.replace("gain: 1/3\n", "gain: 1/3\ngain: 1/3\n")),
        "R00804"
    );
    // unsorted map
    assert_eq!(
        code_of(&t.replace("{ hi: 1.2V, lo: 0V }", "{ lo: 0V, hi: 1.2V }")),
        "R00804"
    );
    // non-canonical spacing
    assert_eq!(
        code_of(&t.replace("{ hi: 1.2V, lo: 0V }", "{hi: 1.2V, lo: 0V}")),
        "R00804"
    );
    assert_eq!(code_of(&t.replace("gain: 1/3", "gain:  1/3")), "R00804");
    // sections out of order
    assert_eq!(
        code_of(
            &t.replace("---request\ncorner: wc\n---values\n", "---values\n")
                .replace("---notes", "---request\ncorner: wc\n---notes")
        ),
        "R00804"
    );
    // CR line end, trailing space, TAB, blank line, no final LF
    assert_eq!(
        code_of(&t.replace("gain: 1/3\n", "gain: 1/3\r\n")),
        "R00804"
    );
    assert_eq!(code_of(&t.replace("gain: 1/3\n", "gain: 1/3 \n")), "R00804");
    assert_eq!(code_of(&t.replace("gain: 1/3\n", "gain:\t1/3\n")), "R00804");
    assert_eq!(
        code_of(&t.replace("gain: 1/3\n", "gain: 1/3\n\n")),
        "R00804"
    );
    assert_eq!(code_of(t.trim_end_matches('\n')), "R00804");
    // a string with a forbidden escape
    assert_eq!(
        code_of(&t.replace("corner: wc", "corner: \"a\\qb\"")),
        "R00804"
    );
    // an empty section
    assert_eq!(
        code_of(&t.replace("---request\ncorner: wc\n", "---request\n")),
        "R00804"
    );
    // a malformed hash field
    assert_eq!(
        code_of(&t.replacen("request_hash: sha256:", "request_hash: sha256:ABC", 1)),
        "R00804"
    );
}

#[test]
fn inline_body_over_64_kib_is_refused() {
    let big = "x".repeat(70 * 1024);
    let t = base_text().replace("corner: wc", &format!("corner: \"{big}\""));
    assert_eq!(code_of(&t), "R00804");
}

#[test]
fn inline_body_under_64_kib_is_accepted() {
    let small = "x".repeat(1024);
    let t = base_text().replace("corner: wc", &format!("corner: \"{small}\""));
    assert_eq!(code_of(&t), "accepted");
}

#[test]
fn r00805_number_not_exact() {
    for bad in [
        "0.50", "1/2", "5e-1", "01", "-0", "2/4", "1*pi", "1.5e3V", "0.10V", "1E3",
    ] {
        let t = base_text().replace("gain: 1/3", &format!("gain: {bad}"));
        assert_eq!(code_of(&t), "R00805", "{bad}");
    }
    for good in [
        "0.5",
        "-0.25",
        "1/12*pi^1",
        "100*pi^1[rad/s]",
        "83.8mA",
        "0..=1",
        "2026-03-02",
        "2026-03-02T10:00:00Z",
        "0x0f",
    ] {
        let t = base_text().replace("gain: 1/3", &format!("gain: {good}"));
        assert_eq!(code_of(&t), "accepted", "{good}");
    }
}

#[test]
fn r00806_enclosure_malformed() {
    let ok = base_text().replace("gain: 1/3", "gain: enclosure 3.22V..=3.366V");
    assert_eq!(code_of(&ok), "accepted");
    for bad in [
        "enclosure 3.4V..=3.3V",
        "enclosure 3V..=4A",
        "enclosure 3V",
        "enclosure x..=y",
    ] {
        let t = base_text().replace("gain: 1/3", &format!("gain: {bad}"));
        assert_eq!(code_of(&t), "R00806", "{bad}");
    }
}

#[test]
fn r00807_profile_version_unsupported() {
    let t = base_text().replace("profile: regolith-profile 1", "profile: regolith-profile 9");
    assert_eq!(code_of(&t), "R00807");
    // a kernel with no profile refuses even v1
    assert!(parse(base_text().as_bytes(), KindRegistry::builtin(), &[]).is_err());
}

#[test]
fn r00808_producer_version_unpinned() {
    for bad in [
        "quartzite",
        "quartzite ^0.1",
        "quartzite 0.1",
        "quartzite >=0.1.0",
        "quartzite 0.1.*",
    ] {
        let t = base_text().replace("producer: quartzite 0.1.0", &format!("producer: {bad}"));
        assert_eq!(code_of(&t), "R00808", "{bad}");
    }
    // a derived carry with no producer line at all
    assert_eq!(
        code_of(&base_text().replace("producer: quartzite 0.1.0\n", "")),
        "R00808"
    );
}

#[test]
fn r00809_adopted_needs_adopted_from() {
    // adopted without adopted_from
    assert_eq!(
        code_of(&base_text().replace("origin: derived", "origin: adopted")),
        "R00809"
    );
    let adopted = base_text().replace(
        "origin: derived\n",
        "origin: adopted\nadopted_from: sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
    );
    assert_eq!(code_of(&adopted), "accepted");
}

#[test]
fn r00809_rebound_needs_rebound_from() {
    // rebound without rebound_from
    assert_eq!(
        code_of(&base_text().replace("origin: derived", "origin: rebound")),
        "R00809"
    );
}

#[test]
fn r00809_measured_needs_custody() {
    // measured without ---custody
    let measured = base_text()
        .replace("origin: derived", "origin: measured")
        .replace("producer: quartzite 0.1.0\n", "");
    assert_eq!(code_of(&measured), "R00809");
}

#[test]
fn r00809_authored_needs_a_source() {
    // authored without any source
    let authored = base_text()
        .replace("origin: derived", "origin: authored")
        .replace("producer: quartzite 0.1.0\n", "");
    assert_eq!(code_of(&authored), "R00809");
    let authored_ok = authored.replace(
        "gain: 1/3",
        "gain: { source: \"datasheet p3\", value: 1/3 }",
    );
    assert_eq!(code_of(&authored_ok), "accepted");
}

#[test]
fn r00809_unknown_origin_word_is_refused() {
    // an unknown origin word
    assert_eq!(
        code_of(&base_text().replace("origin: derived", "origin: guessed")),
        "R00809"
    );
}

#[test]
fn r00811_status_invalid() {
    for bad in ["superseded", "model_invalid", "fine"] {
        let t = base_text().replace("status: ok", &format!("status: {bad}"));
        assert_eq!(code_of(&t), "R00811", "{bad}");
    }
    assert_eq!(
        code_of(&base_text().replace("status: ok", "status: failed")),
        "accepted"
    );
}

#[test]
fn r00812_claim_mode_invalid() {
    let t = base_text().replace("claim_mode: describes", "claim_mode: guesses");
    assert_eq!(code_of(&t), "R00812");
}

#[test]
fn r00813_platform_scope_mismatch() {
    let t = base_text().replace("platform_scope: any", "platform_scope: x86_64-linux");
    let c = p(&sealed(&t)).expect("a scoped carry is read on every host");
    assert!(check_platform_scope(&c, "x86_64-linux").is_ok());
    let e = check_platform_scope(&c, "aarch64-macos").expect_err("another host");
    assert_eq!(e.code().to_string(), "R00813");
}

#[test]
fn r00813_scope_any_fits_every_host() {
    let any = p(&sealed(&base_text())).expect("any");
    assert!(check_platform_scope(&any, "aarch64-macos").is_ok());
}

#[test]
fn r00813_malformed_scope_is_refused() {
    // a malformed scope
    let bad = base_text().replace("platform_scope: any", "platform_scope: Some Host");
    assert_eq!(code_of(&bad), "R00813");
}

fn measured_text() -> String {
    sealed(
        &base_text()
            .replace("kind: Register@1", "kind: TestResult@2")
            .replace("origin: derived", "origin: measured")
            .replace("posture: model_derived", "posture: measured")
            .replace("claim_mode: describes\nproducer: quartzite 0.1.0\n", "")
            .replace("computed_from: []\n", "")
            .replace(
                "---notes",
                "---custody\noperator: \"l.d.\"\nsignature: \"sig-ok\"\nsigned_by: key:op1\n---notes",
            ),
    )
}

fn key() -> OperatorKey {
    OperatorKey {
        name: "key:op1".to_owned(),
        valid_from: "2026-01-01".to_owned(),
        valid_to: "2026-12-31".to_owned(),
        signs: vec!["bench_result".to_owned()],
    }
}

#[test]
fn r00810_signature_invalid() {
    let c = p(&measured_text()).expect("measured carry parses");
    let verify = |_: &OperatorKey, _: &[u8], sig: &str| sig == "\"sig-ok\"";
    assert!(check_signature(&c, &[key()], "2026-06-01", &verify).is_ok());
    // the signed bytes are the self_hash preimage: the signature value is tokenised
    let seen = std::cell::RefCell::new(Vec::new());
    let spy = |_: &OperatorKey, b: &[u8], _: &str| {
        seen.borrow_mut().extend_from_slice(b);
        true
    };
    check_signature(&c, &[key()], "2026-06-01", &spy).expect("spy");
    assert!(
        String::from_utf8(seen.into_inner())
            .expect("utf8")
            .contains("signature: @@LITHOS_SIG@@")
    );
    let code =
        |r: Result<(), regolith_carry::AcceptError>| r.expect_err("refused").code().to_string();
    // unknown key
    assert_eq!(
        code(check_signature(&c, &[], "2026-06-01", &verify)),
        "R00810"
    );
    // outside the window, at both ends
    assert_eq!(
        code(check_signature(&c, &[key()], "2027-01-01", &verify)),
        "R00810"
    );
    assert_eq!(
        code(check_signature(&c, &[key()], "2025-12-31", &verify)),
        "R00810"
    );
    assert!(check_signature(&c, &[key()], "2026-12-31", &verify).is_ok());
    // kind not listed
    let mut k = key();
    k.signs = vec!["fit".to_owned()];
    assert_eq!(
        code(check_signature(&c, &[k], "2026-06-01", &verify)),
        "R00810"
    );
    // bad signature
    let bad = |_: &OperatorKey, _: &[u8], _: &str| false;
    assert_eq!(
        code(check_signature(&c, &[key()], "2026-06-01", &bad)),
        "R00810"
    );
}

#[test]
fn every_emitted_code_is_registered_with_its_slug() {
    let r = Registry::builtin();
    for (code, slug) in regolith_carry::EMITTED_CODES {
        let row = r
            .get(code.parse().expect("code"))
            .unwrap_or_else(|| panic!("{code} unregistered"));
        assert_eq!(row.slug(), *slug, "{code}");
    }
}

#[test]
fn a_refusal_renders_as_a_registered_diagnostic() {
    let e = p(&base_text().replace("lart 1", "lart 7")).expect_err("refused");
    let d = e.to_diag();
    let text = regolith_diag::render_text(&d, Registry::builtin()).expect("registered");
    assert!(text.contains("R00801"), "{text}");
}
