//! E14 `C51401 untyped_value` over generic-part values (cuprite 7.5 E14, 7.3), beyond the
//! corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

/// A board with one generic part line.
fn compile(part: &str) -> Result<Compiled, Failure> {
    let text = format!(
        "board t rev a {{\n  boundary {{ temp_amb: -20degC..=60degC source \"case fixture\" }}\n  \
         derating: none;\n  layout: none source \"case fixture\";\n  power_mode run;\n  {part}\n  \
         unused {{ r1.p1, r1.p2 }}: nc;\n}}\n"
    );
    compile_board(
        Source {
            path: "src/board.cup",
            text: &text,
        },
        &[],
    )
}

fn refused(part: &str) -> String {
    let Err(Failure::User(ds)) = compile(part) else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    assert_eq!(j["code"], "C51401");
    j["message"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn a_quoted_value_is_refused_naming_the_text() {
    let m = refused(r#"part r1: generic.resistor { r: "4.7k", size: 0402 }"#);
    assert!(m.contains("4.7k"));
}

#[test]
fn a_number_with_no_unit_is_refused_before_the_value_check() {
    // the front refuses a bare number against the kind of `r` (R25301), ahead of E14
    assert!(compile("part r1: generic.resistor { r: 2.2, size: 0402 }").is_err());
}

#[test]
fn a_size_outside_the_eia_table_is_refused() {
    refused("part r1: generic.resistor { r: 2.2kohm +/- 1%, size: 0999 }");
}

#[test]
fn a_toleranced_value_with_a_listed_size_compiles() {
    assert!(compile("part r1: generic.resistor { r: 2.2kohm +/- 1%, size: 0402 }").is_ok());
}

#[test]
fn a_bound_needs_no_tolerance() {
    assert!(compile("part r1: generic.resistor { r: >= 2.2kohm, size: 0402 }").is_ok());
}

#[test]
fn a_metric_size_compiles() {
    assert!(compile("part r1: generic.resistor { r: 2.2kohm +/- 1%, size: metric(1005) }").is_ok());
}

#[test]
fn a_nominal_with_a_unit_and_no_tolerance_is_refused() {
    let m = refused("part r1: generic.resistor { r: 2.2kohm, size: 0402 }");
    assert!(m.contains("2.2kohm") && m.contains("tolerance"));
}

#[test]
fn a_nominal_with_a_unit_and_a_tolerance_compiles() {
    assert!(compile("part r1: generic.resistor { r: 2.2kohm +/- 1%, size: 0402 }").is_ok());
}
