//! E3 `C50301 driver_contention` for an output enabled on a rail or a ground (cuprite 7.5 E3,
//! decisions N14-C62 and N14-C167), beyond the corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

const PORT: &str = "{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: \"bench supply, case fixture\") }";

/// One board: a port, a part `m` with the output row `pb7` and `rail`, `ground` as the members
/// of the rail and of the ground reference.
fn board(rail: &str, ground: &str) -> String {
    let nc = if rail.contains("m.pb7") || ground.contains("m.pb7") {
        ""
    } else {
        " m.pb7,"
    };
    format!(
        r#"use lib.fx.fx_mcu_af;
use lib.fx.fx_load;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port j1: Power.dc.in {PORT}
  part m: fx_mcu_af;
  part ld: fx_load;
  unused {{{nc} m.pb9, m.pa7 }}: nc;
  ref gnd: ground {{ j1.gnd, ld.gnd{ground} }}
  rail v3v3 from j1.vin {{ ld.vdd{rail} }}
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

/// Code, message and `line:col` of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal, got {out:?}");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let at = format!("{}:{}", j["span"]["line"], j["span"]["col"]);
    (text(&j["code"]), text(&j["message"]), at)
}

/// The `line:col` of the first `needle` in `text`.
fn place(text: &str, needle: &str) -> String {
    let at = text.find(needle).expect("needle");
    let line = text[..at].matches('\n').count() + 1;
    let col = at - text[..at].rfind('\n').map_or(0, |n| n + 1) + 1;
    format!("{line}:{col}")
}

#[test]
fn rail_output_contention_refuses_an_enabled_output_on_a_rail() {
    let text = board(", m.pb7 as gpio.out", "");
    let (code, message, at) = refusal(compile(&text));
    assert_eq!(code, "C50301");
    assert_eq!(at, place(&text, "m.pb7"));
    assert!(
        message.contains("`m.pb7`") && message.contains("rail `v3v3`"),
        "{message}"
    );
    assert!(
        !message.contains("ground") && !message.contains("`-`"),
        "{message}"
    );
}

#[test]
fn ground_output_contention_refuses_an_enabled_output_on_a_ground() {
    let text = board("", ", m.pb7 as gpio.out");
    let (code, message, at) = refusal(compile(&text));
    assert_eq!(code, "C50301");
    assert_eq!(at, place(&text, "m.pb7"));
    assert!(
        message.contains("`m.pb7`") && message.contains("ground `gnd`"),
        "{message}"
    );
    assert!(
        !message.contains("rail") && !message.contains("`-`"),
        "{message}"
    );
}

#[test]
fn rail_output_accepts_an_input_row_and_a_pin_with_no_function() {
    for member in [", m.pb7 as gpio.in", ", m.pb7"] {
        let out = compile(&board(member, "")).expect("no enabled output on the rail");
        assert_eq!(out.board, "t");
    }
    let out = compile(&board("", ", m.pb7 as gpio.in")).expect("no enabled output on the ground");
    assert_eq!(out.board, "t");
}

#[test]
fn rail_output_accepts_a_board_with_no_output_on_a_rail() {
    let out = compile(&board("", "")).expect("compiles");
    assert!(out.skipped.iter().all(|s| s != "driver_contention"));
}
