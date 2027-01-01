//! IC-DIAG `render_text` and `render_json`: the one printer (lithos 10.1, 13.11; decision U-D14).

use regolith_diag::{
    Code, Diagnostic, Emitter, FixIt, KernelStep, Registry, Replace, Severity, Span, render_json,
    render_json_line, render_text,
};
use serde_json::json;

fn code(s: &str) -> Code {
    s.parse().expect(s)
}

fn sample() -> Diagnostic {
    Diagnostic::new(code("R25201"))
        .arg("literal", "4700")
        .arg("quantity", "a resistance")
        .arg("unit", "ohm")
        .span(Span {
            file: "board/src/sensor.cup".into(),
            line: 41,
            col: 12,
            end_line: 41,
            end_col: 16,
        })
        .fixit(FixIt {
            text: "4700ohm".into(),
            replace: Some(Replace {
                line: 41,
                col: 12,
                end_line: 41,
                end_col: 16,
                with: "4700ohm".into(),
            }),
        })
}

#[test]
fn text_form_is_code_slug_message_then_span_fix_and_notes() {
    let r = Registry::builtin();
    let d = sample().note("first note").note("second note");
    let t = render_text(&d, r).expect("registered");
    let lines: Vec<&str> = t.lines().collect();
    assert!(
        lines[0].starts_with(
            "R25201 dimensionless_literal: `4700` has no unit where `a resistance` is expected"
        ),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], "  --> board/src/sensor.cup:41:12");
    assert_eq!(lines[2], "  = fix: 4700ohm");
    assert_eq!(lines[3], "  = note: first note");
    assert_eq!(lines[4], "  = note: second note");
    assert_eq!(lines.len(), 5);
    assert!(t.ends_with('\n'));
}

#[test]
fn the_message_is_sentence_case_with_a_closing_period() {
    let r = Registry::builtin();
    let d = Diagnostic::new(code("C50101"))
        .arg("pin", "3")
        .arg("part", "u1");
    let t = render_text(&d, r).expect("registered");
    let first = t.lines().next().expect("a line");
    // the CODES.md row (N14-C82, N14-C98) is "pin `<pin>` of `<part>`, or required role ..":
    // the first word is capitalized and the arguments are substituted
    assert!(
        first.starts_with("C50101 unconnected_pin: Pin `3` of `u1`, or required role"),
        "{first}"
    );
    assert!(first.ends_with('.'), "{first}");
}

#[test]
fn no_span_prints_no_arrow_line_and_a_row_fixit_is_used_when_none_is_given() {
    let r = Registry::builtin();
    let d = Diagnostic::new(code("M00101"));
    let t = render_text(&d, r).expect("registered");
    assert!(!t.contains("-->"));
    assert!(t.contains("\n  = fix: `lithos update <package>`"), "{t}");
}

#[test]
fn an_unregistered_code_is_never_printed_bare() {
    let r = Registry::builtin();
    let d = Diagnostic::new(code("R99999"));
    assert!(render_text(&d, r).is_err());
    assert!(render_json(&d, r).is_err());
}

#[test]
fn json_object_has_the_fields_of_lithos_10_1_plus_emitter_and_witness() {
    let r = Registry::builtin();
    let d = sample().witness("bound", "8ms").witness("got", "9.1ms");
    let v = render_json(&d, r).expect("registered");
    assert_eq!(v["v"], json!(1));
    assert_eq!(v["code"], json!("R25201"));
    assert_eq!(v["slug"], json!("dimensionless_literal"));
    assert_eq!(v["severity"], json!("error"));
    assert_eq!(
        v["span"],
        json!({"file":"board/src/sensor.cup","line":41,"col":12,"end_line":41,"end_col":16})
    );
    assert_eq!(
        v["fixit"],
        json!({"text":"4700ohm","replace":{"line":41,"col":12,"end_line":41,"end_col":16,"with":"4700ohm"}})
    );
    assert_eq!(v["notes"], json!([]));
    assert_eq!(v["emitter"], json!("kernel(type_spine)"));
    assert_eq!(v["witness"], json!({"bound":"8ms","got":"9.1ms"}));
    assert!(v.get("reason").is_none());
}

#[test]
fn json_null_span_and_fixit_and_empty_witness() {
    let r = Registry::builtin();
    let d = Diagnostic::new(code("R26332"));
    let v = render_json(&d, r).expect("registered");
    assert_eq!(v["span"], json!(null));
    assert_eq!(v["fixit"], json!(null));
    assert_eq!(v["witness"], json!({}));
}

#[test]
fn json_line_keeps_the_field_order_of_lithos_10_1() {
    let r = Registry::builtin();
    let d = Diagnostic::new(code("R26341")).reason("source_set_changed");
    let line = render_json_line(&d, r).expect("registered");
    assert!(!line.contains('\n'));
    let keys = [
        "\"v\":",
        "\"code\":",
        "\"slug\":",
        "\"severity\":",
        "\"span\":",
        "\"message\":",
        "\"fixit\":",
        "\"notes\":",
        "\"reason\":",
        "\"emitter\":",
        "\"witness\":",
    ];
    let pos: Vec<usize> = keys
        .iter()
        .map(|k| line.find(k).unwrap_or_else(|| panic!("{k} in {line}")))
        .collect();
    assert!(pos.windows(2).all(|w| w[0] < w[1]), "{line}");
    assert!(line.starts_with("{\"v\":1,\"code\":\"R26341\",\"slug\":\"ledger_not_released\""));
}

#[test]
fn a_diagnostic_emitter_overrides_the_row_default() {
    let r = Registry::builtin();
    let d =
        Diagnostic::new(code("C53701")).emitter(Emitter::Product(regolith_diag::Product::Galena));
    let v = render_json(&d, r).expect("registered");
    assert_eq!(v["emitter"], json!("galena"));
    let d = Diagnostic::new(code("R26332")).emitter(Emitter::Kernel(KernelStep::Registry));
    assert_eq!(
        render_json(&d, r).expect("registered")["emitter"],
        json!("kernel(registry)")
    );
}

#[test]
fn severity_is_rendered_and_a_non_waivable_code_cannot_be_lowered() {
    let r = Registry::builtin();
    let d = Diagnostic::new(code("R10101")).severity(Severity::Report);
    let v = render_json(&d, r).expect("registered");
    assert_eq!(v["severity"], json!("error"));
}

#[test]
fn a_remapped_diagnostic_moves_its_span_and_rewrites_its_words() {
    let d = sample().note("in a__b").remapped(
        |s| {
            Some(Span {
                line: s.line + 1,
                ..s.clone()
            })
        },
        |t| t.replace("__", "."),
    );
    let json =
        render_json(&d.remapped(|_| None, str::to_owned), Registry::builtin()).expect("registered");
    assert_eq!(json["span"]["line"], 42);
    assert_eq!(json["notes"][0], "in a.b");
}

#[test]
fn at_gives_the_primary_span_when_one_is_set() {
    assert_eq!(sample().at().map(|s| s.line), Some(41));
    assert!(Diagnostic::new(code("R25201")).at().is_none());
}
