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
}

// Waivers on `inst` and `bus` (decision N14-L901): the one legal slug is `net_unreachable`.

const WAIVER: &str =
    "assumed(net_unreachable, because: \"under the package\", expires: \"2027-03-01\")";

/// `BOARD` with a module and one instance of it carrying `waiver` (nothing when empty).
fn with_instance(waiver: &str) -> String {
    let text = BOARD.replace("board t rev a {", "module chan() { }\nboard t rev a {");
    text.replace(
        "  net n1:",
        &format!("  inst m1 = chan() {waiver};\n  net n1:"),
    )
}

fn refusal_code(r: Result<Compiled, Failure>) -> String {
    let Err(Failure::User(ds)) = r else {
        panic!("expected a refusal");
    };
    let j = render_json(&ds[0], Registry::builtin()).expect("registered");
    j["code"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn a_waiver_on_an_instance_is_accepted() {
    let c = compile_with(
        &facets(", role: none", ", role: none"),
        &with_instance(WAIVER),
    )
    .expect("compiles");
    assert!(unproved_e16(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn a_waiver_on_an_instance_covers_no_net_of_the_parent() {
    let c = compile_with(&facets("", ""), &with_instance(WAIVER)).expect("compiles");
    assert_eq!(
        unproved_e16(&c),
        ["unproved: net_class_unread:s"],
        "{:?}",
        c.erc
    );
}

#[test]
fn another_slug_on_an_instance_is_waiver_unused() {
    let w = WAIVER.replace("net_unreachable", "driver_contention");
    let r = compile_with(&facets("", ""), &with_instance(&w));
    assert_eq!(refusal_code(r), "R25905");
}

const BUS: &str = r#"use lib.fx.fx_i2c_ctl;
use lib.fx.fx_i2c_tgt;
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part m: fx_i2c_ctl;
  part s: fx_i2c_tgt;
  bus i2c_main: I2c {
    controller: m.i2c1(..),
    target: s.i2c(..)
  } WAIVER;
}
"#;

#[test]
fn a_waiver_on_a_bus_is_accepted() {
    // The bare bus has no pull, so both boards stop at C50302; the waiver changes nothing.
    let waived = refusal_code(compile_with(FX, &BUS.replace("WAIVER", WAIVER)));
    let bare = refusal_code(compile_with(FX, &BUS.replace(" WAIVER", "")));
    assert_eq!(waived, "C50302");
    assert_eq!(waived, bare);
}

#[test]
fn another_slug_on_a_bus_is_waiver_unused() {
    let text = BUS.replace(
        "WAIVER",
        &WAIVER.replace("net_unreachable", "driver_contention"),
    );
    assert_eq!(refusal_code(compile_with(FX, &text)), "R25905");
}
