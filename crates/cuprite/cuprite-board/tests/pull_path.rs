//! E3 `C50302 pull_path_count` for an open-drain net with no pull path (cuprite 7.5 E3,
//! decision N14-C168), beyond the corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

const PORT: &str = "{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: \"bench supply, case fixture\") }";

/// One board: `parts` are extra `part` lines, `rail` the extra rail members, `net` the members
/// of the open-drain net `n`; `d` is an open-drain driver.
fn board(parts: &str, rail: &str, net: &str) -> String {
    format!(
        r#"use lib.fx.fx_od;
use lib.fx.fx_in;
use lib.fx.fx_mcu_pu;
use lib.fx.fx_mcu_uart;
use lib.fx.fx_hdr3;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od;
  part c: fx_in;
  {parts}
  port j1: Power.dc.in {PORT}
  ref gnd: ground {{ j1.gnd }}
  rail v3v3 from j1.vin {{ {rail} }}
  net n: open_drain {{ d.o, {net} }}
}}
"#
    )
}

const RES: &str = "part r1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }";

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

#[test]
fn pull_path_zero_refused_names_the_net_at_the_net() {
    let text = board("", "", "c.i");
    let (code, message, at) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert_eq!(at, "17:7");
    assert!(
        message.contains("net `n`") && message.contains("no pull path"),
        "{message}"
    );
}

#[test]
fn pull_path_counts_an_external_resistor_to_a_rail() {
    let text = board(RES, "r1.p1", "c.i, r1.p2");
    let out = compile(&text).expect("a resistor is a pull path");
    assert!(out.skipped.iter().all(|s| s != "pull_path"));
}

#[test]
fn pull_path_counts_an_internal_pull_row_and_a_suffix() {
    let in_pu = "part u: fx_mcu_pu;\n  part c2: fx_in;";
    for member in ["u.pa0 as gpio.in_pu", "u.pa0 as gpio.in pull(up)"] {
        let text = board(in_pu, "u.vdd", member);
        let out = compile(&text).expect("an internal pull is a pull path");
        assert_eq!(out.board, "t");
    }
}

#[test]
fn pull_path_refuses_a_stated_input_row_that_pulls_nothing() {
    let parts = "part u: fx_mcu_pu;";
    let text = board(parts, "u.vdd", "u.pa0 as gpio.in");
    let (code, _, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
}

#[test]
fn pull_path_unread_member_is_named_not_refused() {
    let parts = "port uart: Uart.dte on fx_hdr3.receptacle(3) { transient: none(because: \"bench supply, case fixture\"), pins { txd: 1, rxd: 2, gnd: 3 } }";
    let text = board(parts, "", "uart.txd");
    let out = compile(&text).expect("a connector may be pulled on the mated board");
    assert!(out.skipped.iter().any(|s| s == "pull_path"));
}

#[test]
fn pull_path_ignores_a_push_pull_net() {
    let text = board("", "", "c.i").replace("open_drain", "push_pull");
    let out = compile(&text);
    assert!(
        !matches!(&out, Err(Failure::User(ds)) if ds.iter().any(|d| format!("{d:?}").contains("C50302")))
    );
}
