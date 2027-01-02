//! E-facet `C52202 af_conflict` (cuprite 7.3 `af`), beyond the corpus case: one signal on two
//! pins, one pin with two functions, a strap on a pad that carries a peripheral signal.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// One board of the fixture parts: `body` follows the header lines.
fn board(body: &str) -> String {
    format!(
        r#"use lib.fx.fx_mcu_af;
use lib.fx.fx_in;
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

/// Code and message of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    (text(&j["code"]), text(&j["message"]))
}

const PARTS: &str = "part u2: fx_mcu_af;\n  part b: fx_in;\n  part c: fx_in;\n  ";

/// The one refusal of `nets`, as (code, message, line:col).
fn af_refusal(nets: &str) -> (String, String, String) {
    let body = format!("{PARTS}{nets}");
    let text = board(&body);
    let Err(Failure::User(ds)) = compile(&text) else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let s = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    (s(&j["code"]), s(&j["message"]), format!("{}", j["line"]))
}

#[test]
fn a_signal_on_two_pins_is_refused_naming_both_pins() {
    let (code, message, _) = af_refusal(
        "net n1: push_pull { u2.pb9 as i2c1.sda, b.i }\n  net n2: push_pull { u2.pb7 as i2c1.sda, c.i }",
    );
    assert_eq!(code, "C52202");
    for word in ["i2c1.sda", "pb9", "pb7"] {
        assert!(message.contains(word), "{word} missing: {message}");
    }
}

#[test]
fn one_pin_bound_to_two_functions_is_refused() {
    let (code, message, _) =
        af_refusal("net n1: push_pull { u2.pb7 as i2c1.sda, u2.pb7 as gpio.out, b.i }");
    assert_eq!(code, "C52202");
    assert!(message.contains("pb7"), "{message}");
}

#[test]
fn a_strap_on_a_pad_with_a_peripheral_signal_is_refused() {
    let (code, message, _) = af_refusal(
        "net bt: strap { u2.pb9, b.i }\n  boot u2 { mode: strap(bt) -> .flash, debug: swd, reset: none }",
    );
    assert_eq!(code, "C52202");
    assert!(message.contains("pb9"), "{message}");
}
