//! E2 `C50201 undriven_input` on a signal net (cuprite 7.5 E2, decisions N14-L593, N14-L597):
//! a net with an input member has a driver in every case, beyond the corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// One board of the fixture parts: `body` follows the header lines.
fn board(body: &str) -> String {
    format!(
        r#"use lib.fx.fx_out;
use lib.fx.fx_in;
use lib.fx.fx_bidir;
use lib.fx.fx_sw2;
use lib.fx.fx_load;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  {body}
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
    let source = Source {
        path: "src/board.cup",
        text,
    };
    compile_board(source, &facets)
}

/// Code, message and `line:col` of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let at = format!("{}:{}", j["span"]["line"], j["span"]["col"]);
    (text(&j["code"]), text(&j["message"]), at)
}

/// The supply of a board that has a rail and a ground: `u2` draws from `v3v3`.
const SUPPLY: &str = "part u2: fx_load;\n  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: \"bench supply, case fixture\") }\n  ref gnd: ground { j1.gnd, u2.gnd }\n  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }\n  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }\n  ";

#[test]
fn an_input_with_no_driver_is_refused_at_the_net_naming_the_mode_and_the_waiver() {
    let body = "part b: fx_in;\n  part c: fx_in;\n  net n: push_pull { b.i, c.i }";
    let (code, message, at) = refusal(compile(&board(body)));
    assert_eq!(code, "C50201");
    // the span is the net name, on the line after the header and the parts
    assert_eq!(at, "13:7", "{message}");
    for want in ["n", "run", "floating_ok"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn an_input_with_a_driver_is_accepted() {
    let body = "part a: fx_out;\n  part b: fx_in;\n  net n: push_pull { a.o, b.i }";
    assert!(compile(&board(body)).is_ok());
}

#[test]
fn a_sole_bidirectional_pin_is_not_its_own_driver() {
    let body = "part b: fx_bidir;\n  net n: push_pull { b.io }";
    let (code, message, _) = refusal(compile(&board(body)));
    assert_eq!(code, "C50201");
    assert!(message.contains('n'), "{message}");
}

#[test]
fn a_bidirectional_pin_with_a_second_driver_is_accepted() {
    let body = "part a: fx_out;\n  part b: fx_bidir;\n  net n: push_pull { a.o, b.io }";
    assert!(compile(&board(body)).is_ok());
}

#[test]
fn a_tri_state_pin_drives_only_bound_as_gpio_out() {
    let unbound = "part a: fx_bidir;\n  part b: fx_in;\n  net n: push_pull { a.io, b.i }";
    let (code, _, _) = refusal(compile(&board(unbound)));
    assert_eq!(code, "C50201");
}

#[test]
fn a_tri_state_pin_bound_as_gpio_out_drives() {
    let bound = "part a: fx_bidir;\n  part b: fx_in;\n  net n: push_pull { a.io as gpio.out, b.i }";
    assert!(compile(&board(bound)).is_ok());
}

#[test]
fn a_pull_resistor_to_a_rail_counts_as_the_driver() {
    let body = format!(
        "{SUPPLY}part b: fx_in;\n  part r: generic.resistor {{ r: 10kohm +/- 1%, size: 0402 }} source \"case fixture\"\n  rail v3v3 from j1.vin {{ u2.vdd, r.p1 }}\n  net n: push_pull {{ b.i, r.p2 }}"
    );
    assert!(compile(&board(&body)).is_ok());
}

#[test]
fn an_open_switch_leaves_the_net_undriven_and_names_the_case() {
    let supply = SUPPLY.replace("u2.gnd }", "u2.gnd, sw1.p2 }");
    let body = format!(
        "{supply}part b: fx_in;\n  part sw1: fx_sw2;\n  rail v3v3 from j1.vin {{ u2.vdd }}\n  net n: push_pull {{ b.i, sw1.p1 }}"
    );
    let (code, message, _) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50201");
    assert!(message.contains("sw1"), "{message}");
    assert!(message.contains("open"), "{message}");
}

#[test]
fn a_floating_ok_waiver_admits_the_net() {
    let body = "part b: fx_in;\n  part c: fx_in;\n  net n: push_pull { b.i, c.i } assumed(floating_ok, because: \"strapped at test\", expires: \"2027-12-31\");";
    assert!(compile(&board(body)).is_ok());
}

#[test]
fn a_waiver_missing_a_field_is_refused() {
    let body = "part b: fx_in;\n  part c: fx_in;\n  net n: push_pull { b.i, c.i } assumed(floating_ok, because: \"strapped at test\");";
    let (code, _, _) = refusal(compile(&board(body)));
    assert_eq!(code, "R10201");
}
