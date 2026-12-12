//! The diagnostic-case pass rule of lithos 11.11 (Runner rule) over two record streams.

use lithos_conformance::judge::{RunOutput, judge_diagnostic};
use lithos_conformance::stanza::Stanza;
use lithos_conformance::stream::parse_stream;

const STANZA: &str = r#"schema = 1
code = "Q25508"
slug = "nonfinite_into_state"
emitter = "quartzite"
stage = 2
also_allow = ["C53723"]
[[refuse]]
at = "src/main.qz:4:26"
message_contains = ["q_ref", "to(f32, .check)"]
witness = { bound = "8ms" }
[accept]
allow = ["R26301"]
"#;

/// One diagnostic line; `extra` is spliced in before the closing brace.
fn diag(
    code: &str,
    slug: &str,
    severity: &str,
    at: Option<(&str, u32, u32)>,
    message: &str,
    extra: &str,
) -> String {
    let span = at.map_or_else(
        || "null".to_owned(),
        |(f, l, c)| {
            format!(r#"{{"file":"{f}","line":{l},"col":{c},"end_line":{l},"end_col":{c}}}"#)
        },
    );
    format!(
        r#"{{"v":1,"code":"{code}","slug":"{slug}","severity":"{severity}","span":{span},"message":"{message}","fixit":{{"text":"to(f32, .check)","replace":null}},"notes":[]{extra}}}"#
    )
}

const GOOD_EXTRA: &str = r#","emitter":"quartzite","witness":{"bound":"8ms","got":"9ms"}"#;

fn summary(exit: i32) -> String {
    format!(
        r#"{{"v":1,"summary":true,"verb":"check","selector":null,"counts":{{"error":0,"report":0,"proved":0,"graded":0,"unproved":0,"open_obligations":0}},"exit":{exit}}}"#
    )
}

fn run(exit: i32, lines: &[String]) -> RunOutput {
    let mut text = lines.join("\n");
    text.push('\n');
    text.push_str(&summary(exit));
    RunOutput {
        exit,
        records: parse_stream(text.as_bytes()).expect("stream"),
    }
}

fn primary() -> String {
    diag(
        "Q25508",
        "nonfinite_into_state",
        "error",
        Some(("src/main.qz", 4, 26)),
        "q_ref may be NaN",
        GOOD_EXTRA,
    )
}

fn judge(refuse: &RunOutput, accept: &RunOutput) -> Vec<String> {
    judge_diagnostic(&Stanza::parse(STANZA).expect("stanza"), refuse, accept)
}

#[test]
fn the_expected_refusal_and_a_clean_accept_pass() {
    // Message substrings may come from the fix-it text (template plus fix-it).
    assert_eq!(
        judge(&run(1, &[primary()]), &run(0, &[])),
        Vec::<String>::new()
    );
}

#[test]
fn a_missing_refusal_fails() {
    let f = judge(&run(0, &[]), &run(0, &[]));
    assert!(f.iter().any(|m| m.contains("Q25508")), "{f:?}");
}

#[test]
fn a_wrong_span_fails() {
    let moved = diag(
        "Q25508",
        "nonfinite_into_state",
        "error",
        Some(("src/main.qz", 4, 27)),
        "q_ref",
        GOOD_EXTRA,
    );
    assert!(!judge(&run(1, &[moved]), &run(0, &[])).is_empty());
}

#[test]
fn a_missing_message_substring_fails() {
    let line = primary().replace(r#""text":"to(f32, .check)""#, r#""text":"to(f64)""#);
    assert!(!judge(&run(1, &[line]), &run(0, &[])).is_empty());
}

#[test]
fn a_witness_mismatch_or_absence_fails() {
    let wrong = primary().replace(r#""bound":"8ms""#, r#""bound":"9ms""#);
    assert!(!judge(&run(1, &[wrong]), &run(0, &[])).is_empty());
    let absent = diag(
        "Q25508",
        "nonfinite_into_state",
        "error",
        Some(("src/main.qz", 4, 26)),
        "q_ref",
        r#","emitter":"quartzite""#,
    );
    assert!(!judge(&run(1, &[absent]), &run(0, &[])).is_empty());
}

#[test]
fn the_emitter_and_slug_must_match() {
    let wrong_emitter = primary().replace(r#""emitter":"quartzite""#, r#""emitter":"cuprite""#);
    assert!(!judge(&run(1, &[wrong_emitter]), &run(0, &[])).is_empty());
    let wrong_slug = primary().replace("nonfinite_into_state", "other_slug");
    assert!(!judge(&run(1, &[wrong_slug]), &run(0, &[])).is_empty());
}

#[test]
fn the_code_must_appear_exactly_once() {
    let f = judge(&run(1, &[primary(), primary()]), &run(0, &[]));
    assert!(!f.is_empty());
}

#[test]
fn another_error_in_the_refuse_run_fails() {
    let other = diag("R25201", "dimensionless_literal", "error", None, "m", "");
    assert!(!judge(&run(1, &[primary(), other]), &run(0, &[])).is_empty());
}

#[test]
fn also_allow_and_accept_allow_codes_are_tolerated_in_the_refuse_run() {
    let also = diag("C53723", "regen_latency_unproved", "report", None, "m", "");
    let allowed = diag("R26301", "export_unproved", "report", None, "m", "");
    let refuse = run(1, &[primary(), also, allowed]);
    assert_eq!(judge(&refuse, &run(0, &[])), Vec::<String>::new());
}

#[test]
fn level_off_is_ignored() {
    let off = diag("R25201", "dimensionless_literal", "off", None, "m", "");
    let refuse = run(1, &[primary(), off]);
    assert_eq!(judge(&refuse, &run(0, &[])), Vec::<String>::new());
}

#[test]
fn the_refuse_exit_follows_the_exit_class() {
    // A design code at level error exits 1 (lithos 10.1, Exit classes).
    assert!(!judge(&run(0, &[primary()]), &run(0, &[])).is_empty());
    assert!(!judge(&run(2, &[primary()]), &run(0, &[])).is_empty());
}

#[test]
fn the_accept_run_must_not_emit_the_code_and_only_allowed_others() {
    assert!(!judge(&run(1, &[primary()]), &run(1, &[primary()])).is_empty());
    let other = diag("R25201", "dimensionless_literal", "error", None, "m", "");
    assert!(!judge(&run(1, &[primary()]), &run(1, &[other])).is_empty());
    let allowed = diag("R26301", "export_unproved", "report", None, "m", "");
    assert_eq!(
        judge(&run(1, &[primary()]), &run(0, &[allowed])),
        Vec::<String>::new()
    );
}

#[test]
fn a_further_refuse_entry_is_matched_by_its_own_code() {
    let two = STANZA.replace(
        "[accept]",
        "[[refuse]]\ncode = \"Q25509\"\nslug = \"second\"\nat = \"src/main.qz:9:1\"\nmessage_contains = [\"x\"]\nwitness = {}\n[accept]",
    );
    let stanza = Stanza::parse(&two).expect("stanza");
    let second = diag(
        "Q25509",
        "second",
        "error",
        Some(("src/main.qz", 9, 1)),
        "x",
        r#","emitter":"quartzite""#,
    );
    assert_eq!(
        judge_diagnostic(&stanza, &run(1, &[primary(), second]), &run(0, &[])),
        Vec::<String>::new()
    );
    assert!(!judge_diagnostic(&stanza, &run(1, &[primary()]), &run(0, &[])).is_empty());
}

#[test]
fn exit_classes_follow_the_highest_class_in_the_stream() {
    use lithos_conformance::exit::exit_class;
    assert_eq!(exit_class("Q25508"), 1);
    assert_eq!(exit_class("M00109"), 2);
    assert_eq!(exit_class("R26310"), 3);
    assert_eq!(exit_class("M00115"), 4);
    assert_eq!(exit_class("M00113"), 5);
}

#[test]
fn a_stream_line_that_is_not_v1_json_is_an_error() {
    assert!(parse_stream(b"not json\n").is_err());
    assert!(parse_stream(br#"{"v":2,"summary":true}"#).is_err());
    assert!(parse_stream(br#"{"v":1,"code":"R1","slug":"s","severity":"warn","span":null,"message":"","fixit":null,"notes":[]}"#).is_err());
    assert!(
        parse_stream(b"\n\n")
            .expect("blank lines are skipped")
            .is_empty()
    );
}
