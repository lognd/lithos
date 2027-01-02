//! The `--format json` objects of lithos 10.1 (decision Q160) deserialize into the protocol types.

use lithos_protocol::{Diagnostic, Severity, Summary};

/// The diagnostic example of lithos 10.1, Machine output, verbatim.
const DIAG: &str = r#"{"v":1,"code":"R25201","slug":"dimensionless_literal","severity":"error","span":{"file":"board/src/sensor.cup","line":41,"col":12,"end_line":41,"end_col":16},"message":"`4700` has no unit where a resistance is expected","fixit":{"text":"4700ohm","replace":{"line":41,"col":12,"end_col":16,"with":"4700ohm"}},"notes":[]}"#;

/// The summary example of lithos 10.1, Machine output, verbatim.
const SUMMARY: &str = r#"{"v":1,"summary":true,"verb":"check","selector":null,"counts":{"error":1,"report":0,"proved":12,"graded":3,"unproved":1,"open_obligations":0},"exit":1}"#;

#[test]
fn the_spec_diagnostic_example_deserializes() {
    let d: Diagnostic = serde_json::from_str(DIAG).expect("diagnostic");
    assert_eq!(d.v, 1);
    assert_eq!(d.code, "R25201");
    assert_eq!(d.slug, "dimensionless_literal");
    assert_eq!(d.severity, Severity::Error);
    let span = d.span.expect("span");
    assert_eq!(
        (span.file.as_str(), span.line, span.col),
        ("board/src/sensor.cup", 41, 12)
    );
    assert_eq!(d.fixit.expect("fixit").text, "4700ohm");
    assert!(d.notes.is_empty());
    assert!(d.emitter.is_none());
    assert!(d.witness.is_none());
}

#[test]
fn severity_warn_is_not_a_severity() {
    let warn = DIAG.replace(r#""severity":"error""#, r#""severity":"warn""#);
    assert!(serde_json::from_str::<Diagnostic>(&warn).is_err());
}

#[test]
fn a_null_span_and_null_fixit_are_accepted() {
    let line = r#"{"v":1,"code":"R26301","slug":"export_unproved","severity":"report","span":null,"message":"m","fixit":null,"notes":["n"]}"#;
    let d: Diagnostic = serde_json::from_str(line).expect("diagnostic");
    assert_eq!(d.severity, Severity::Report);
    assert!(d.span.is_none() && d.fixit.is_none());
}

#[test]
fn emitter_and_witness_are_read_when_present() {
    let line = r#"{"v":1,"code":"C53701","slug":"current_sampled_early","severity":"error","span":null,"message":"m","fixit":null,"notes":[],"emitter":"quartzite","witness":{"duty_max":"0.95"}}"#;
    let d: Diagnostic = serde_json::from_str(line).expect("diagnostic");
    assert_eq!(d.emitter.as_deref(), Some("quartzite"));
    assert_eq!(d.witness.expect("witness")["duty_max"], "0.95");
}

#[test]
fn the_spec_summary_example_deserializes() {
    let s: Summary = serde_json::from_str(SUMMARY).expect("summary");
    assert!(s.summary);
    assert_eq!(s.verb, "check");
    assert_eq!(s.counts.error, 1);
    assert_eq!(s.counts.proved, 12);
    assert_eq!(s.exit, 1);
}
