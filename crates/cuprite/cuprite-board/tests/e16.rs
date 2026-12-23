//! E16 `net_class_unread` per pin (cuprite 7.5, decision N14-L919): the trigger is a pin, not a
//! class, and `role: none` states an ordinary data input.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// Facets of this file: a sensor with one reset-like input and one data input, each with the
/// roles written or not. `{r1}` and `{r2}` take `, role: <word>` or nothing.
fn facets(r1: &str, r2: &str) -> String {
    format!(
        r#"{FX}
facet fx_sens {{
    mpn: "FX-SENS", maker: "fixture", class: sensor, package: "FX", origin: .vendor, author: "t43",
    document: {{ name: "docs/fx.pdf", rev: "1", sha256: generated }}, reviewed: {{ by: "slice", on: "2026-11-15" }},
    pins: {{ rst: {{ pads: [1], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V{r1} }}, din: {{ pads: [2], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V{r2} }} }},
}} source datasheet(page: 1, table: "fixture")
"#
    )
}

const BOARD: &str = r#"use lib.fx.fx_out;
use lib.fx.fx_sens;
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_out;
  part s: fx_sens;
  net n1: push_pull { a.o, s.rst }
  net n2: push_pull { b.o, s.din }
}
"#;

fn compile_with(fx: &str, text: &str) -> Result<Compiled, Failure> {
    let facets = [(
        "lib.fx",
        Source {
            path: "lib.fx",
            text: fx,
        },
    )];
    compile_board(
        Source {
            path: "src/board.cup",
            text,
        },
        &facets,
    )
}

fn unproved_e16(c: &Compiled) -> Vec<&str> {
    c.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E16")
        .map(|(_, why)| why.as_str())
        .collect()
}

#[test]
fn a_sensor_reset_with_no_role_is_unread_once_per_part() {
    let c = compile_with(&facets("", ""), BOARD).expect("compiles");
    assert_eq!(
        unproved_e16(&c),
        ["unproved: net_class_unread:s"],
        "{:?}",
        c.erc
    );
    assert!(
        c.skipped.contains(&"net_class_unread:s".to_owned()),
        "{:?}",
        c.skipped
    );
}

#[test]
fn one_role_stated_and_the_other_pin_unread_is_still_unread() {
    let c = compile_with(&facets(", role: reset", ""), BOARD).expect("compiles");
    assert_eq!(
        unproved_e16(&c),
        ["unproved: net_class_unread:s"],
        "{:?}",
        c.erc
    );
}

#[test]
fn role_none_on_every_input_proves_the_part() {
    let c = compile_with(&facets(", role: none", ", role: none"), BOARD).expect("compiles");
    assert!(unproved_e16(&c).is_empty(), "{:?}", c.erc);
    assert!(
        !c.skipped.iter().any(|s| s.starts_with("net_class_unread")),
        "{:?}",
        c.skipped
    );
}

#[test]
fn a_testpoint_on_the_net_reads_the_pin() {
    let text = BOARD.replace(
        "net n2:",
        "testpoint tp1: Probe { net: n1, class: .pad, side: .top }\n  net n2:",
    );
    let text = text.replace(
        "}\n}\n",
        "}\n  testpoint tp2: Probe { net: n2, class: .pad, side: .top }\n}\n",
    );
    let c = compile_with(&facets("", ""), &text).expect("compiles");
    assert!(unproved_e16(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn a_role_word_outside_the_list_is_r10201() {
    let Err(Failure::User(ds)) = compile_with(&facets(", role: sensor_reset", ""), BOARD) else {
        panic!("expected a refusal");
    };
    let j = render_json(&ds[0], Registry::builtin()).expect("registered");
    assert_eq!(j["code"], "R10201", "{j}");
    let message = j["message"].as_str().unwrap_or_default();
    for want in ["role", "sensor_reset", "none"] {
        assert!(message.contains(want), "{message}");
    }
}
