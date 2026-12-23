//! E15 probes (cuprite 7.5, 7.3 Objects, decision N14-L906): a testpoint with no `side` or no
//! `class` is counted by no row; a rail or ground whose only probes lack one leaves E15
//! `unproved: missing_fact <testpoint>.side` (or `.class`), and one complete probe proves it.
//! An unknown `side`, `class` or key is `R10201 syntax_unexpected`.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// The board of the `C51501_rail_unprobed` cases with `probes` as the testpoint rows.
fn board(probes: &str) -> String {
    format!(
        r#"use lib.fx.fx_load;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in {{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }}
  ref gnd: ground {{ j1.gnd, u2.gnd }}
  rail v3v3 from j1.vin {{ u2.vdd }}
{probes}
}}
"#
    )
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let facets = [(
        "lib.fx",
        Source {
            path: "lib.fx",
            text: FX,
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

fn e15(c: &Compiled) -> Vec<&str> {
    c.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E15")
        .map(|(_, why)| why.as_str())
        .collect()
}

fn refusal_code(r: Result<Compiled, Failure>) -> String {
    let Err(Failure::User(ds)) = r else {
        panic!("expected a refusal");
    };
    let j = render_json(&ds[0], Registry::builtin()).expect("registered");
    j["code"].as_str().unwrap_or_default().to_owned()
}

const GND: &str = "testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }";

#[test]
fn a_probe_with_no_side_leaves_e15_unproved_naming_the_side() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, class: .pogo }}\n  {GND}"
    ));
    let c = compile(&text).expect("compiles");
    assert_eq!(
        e15(&c),
        ["unproved: missing_fact tp_3v3.side"],
        "{:?}",
        c.erc
    );
}

#[test]
fn a_probe_with_no_class_leaves_e15_unproved_naming_the_class() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, side: .top }}\n  {GND}"
    ));
    let c = compile(&text).expect("compiles");
    assert_eq!(
        e15(&c),
        ["unproved: missing_fact tp_3v3.class"],
        "{:?}",
        c.erc
    );
}

#[test]
fn a_ground_probe_with_no_side_is_unproved_the_same_way() {
    let text = board(
        "  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }\n  testpoint tp_gnd: Probe { net: gnd, class: .pad }",
    );
    let c = compile(&text).expect("compiles");
    assert_eq!(
        e15(&c),
        ["unproved: missing_fact tp_gnd.side"],
        "{:?}",
        c.erc
    );
}

#[test]
fn the_first_incomplete_probe_in_name_order_is_named() {
    let text = board(&format!(
        "  testpoint tp_b: Probe {{ net: v3v3, class: .pogo }}\n  testpoint tp_a: Probe {{ net: v3v3, side: .top }}\n  {GND}"
    ));
    let c = compile(&text).expect("compiles");
    assert_eq!(
        e15(&c),
        ["unproved: missing_fact tp_a.class"],
        "{:?}",
        c.erc
    );
}

#[test]
fn a_probe_with_neither_key_names_both_facts() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3 }}\n  {GND}"
    ));
    let c = compile(&text).expect("compiles");
    assert_eq!(
        e15(&c),
        [
            "unproved: missing_fact tp_3v3.side",
            "unproved: missing_fact tp_3v3.class"
        ],
        "{:?}",
        c.erc
    );
}

#[test]
fn a_second_complete_probe_on_the_same_rail_proves_it() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, class: .pogo }}\n  testpoint tp_3v3b: Probe {{ net: v3v3, class: .pad, side: .top }}\n  {GND}"
    ));
    let c = compile(&text).expect("compiles");
    assert!(e15(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn probes_of_different_rails_may_be_on_different_sides() {
    let text = board(
        "  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .top }\n  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }",
    );
    let c = compile(&text).expect("compiles");
    assert!(e15(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn a_complete_probe_on_another_net_does_not_prove_the_rail() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, class: .pogo }}\n  {GND}\n  testpoint tp_x: Probe {{ net: gnd, class: .pad, side: .top }}"
    ));
    let c = compile(&text).expect("compiles");
    assert_eq!(
        e15(&c),
        ["unproved: missing_fact tp_3v3.side"],
        "{:?}",
        c.erc
    );
}

#[test]
fn a_rail_with_no_probe_at_all_is_not_a_missing_fact() {
    let c = compile(&board(&format!("  {GND}"))).expect("compiles");
    assert!(e15(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn an_unknown_probe_key_is_r10201() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, class: .pogo, side: .bottom, colour: red }}\n  {GND}"
    ));
    assert_eq!(refusal_code(compile(&text)), "R10201");
}

#[test]
fn an_unknown_side_is_r10201() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, class: .pogo, side: .left }}\n  {GND}"
    ));
    assert_eq!(refusal_code(compile(&text)), "R10201");
}

#[test]
fn an_unknown_class_is_r10201() {
    let text = board(&format!(
        "  testpoint tp_3v3: Probe {{ net: v3v3, class: .clip, side: .top }}\n  {GND}"
    ));
    assert_eq!(refusal_code(compile(&text)), "R10201");
}
