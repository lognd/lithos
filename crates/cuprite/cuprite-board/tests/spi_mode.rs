//! E10 `C51003 bus_mode_mismatch` beyond the corpus cases (cuprite 7.5, decision N14-L921): the
//! mode list, the select net, the join `join:E10_spi_mode`, and the facts a bus lacks.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

const JOIN: &str = "join:E10_spi_mode";

/// One SPI bus: `fx_spi_c` as controller, targets `u4` and `u5`. With `shared` both targets sit on
/// the one select net `cs`; without it each has its own.
fn board(u4: &str, u5: &str, shared: bool) -> String {
    let (nets, probes) = if shared {
        (
            "net cs: push_pull { u2.cs0, u4.cs_n, u5.cs_n }\n  unused { u2.cs1 }: nc;",
            "testpoint tp_cs: Probe { net: cs, class: .pad, side: .top }",
        )
    } else {
        (
            "net cs4: push_pull { u2.cs0, u4.cs_n }\n  net cs5: push_pull { u2.cs1, u5.cs_n }",
            "testpoint tp_cs4: Probe { net: cs4, class: .pad, side: .top }\n  testpoint tp_cs5: Probe { net: cs5, class: .pad, side: .top }",
        )
    };
    format!(
        r#"use lib.fx.fx_spi_c;
use lib.fx.{u4};
use lib.fx.{u5};
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_spi_c;
  part u4: {u4};
  part u5: {u5};
  net sck: push_pull {{ u2.sck as spi1.sck, u4.sck, u5.sck }}
  net mosi: push_pull {{ u2.mosi as spi1.mosi, u4.sdi, u5.sdi }}
  net miso: push_pull arbitrated_by u2 {{ u2.miso as spi1.miso, u4.sdo, u5.sdo }}
  {nets}
  testpoint tp_sck: Probe {{ net: sck, class: .pad, side: .top }}
  testpoint tp_mosi: Probe {{ net: mosi, class: .pad, side: .top }}
  testpoint tp_miso: Probe {{ net: miso, class: .pad, side: .top }}
  {probes}
}}
"#
    )
}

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

fn compile(text: &str) -> Result<Compiled, Failure> {
    compile_with(FX, text)
}

/// Code, message and span of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String, (u64, u64)) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let at = (
        j["span"]["line"].as_u64().unwrap_or(0),
        j["span"]["col"].as_u64().unwrap_or(0),
    );
    (text(&j["code"]), text(&j["message"]), at)
}

fn unproved_e10(c: &Compiled) -> Vec<&str> {
    c.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E10")
        .map(|(_, why)| why.as_str())
        .collect()
}

#[test]
fn two_modes_on_one_select_net_are_refused_at_the_later_part() {
    let (code, message, at) = refusal(compile(&board("fx_spi_m0", "fx_spi_m3", true)));
    assert_eq!(code, "C51003");
    assert_eq!(at, (11, 8), "{message}");
    for want in ["spi1", "u4", "u5", "common"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_shared_mode_on_one_select_net_is_proved() {
    let c = compile(&board("fx_spi_m0", "fx_spi_m0", true)).expect("compiles");
    assert!(unproved_e10(&c).is_empty(), "{:?}", c.erc);
    assert!(!c.skipped.contains(&JOIN.to_owned()), "{:?}", c.skipped);
}

#[test]
fn a_mode_list_with_a_common_mode_is_proved() {
    let c = compile(&board("fx_spi_m0", "fx_spi_ml", true)).expect("compiles");
    assert!(unproved_e10(&c).is_empty(), "{:?}", c.erc);
    assert!(!c.skipped.contains(&JOIN.to_owned()), "{:?}", c.skipped);
}

#[test]
fn a_mode_list_with_no_common_mode_is_refused() {
    // fx_spi_m3 is mode 3; a list [1, 2] shares nothing with it
    let fx = FX.replacen("mode: [0, 3]", "mode: [1, 2]", 1);
    let text = board("fx_spi_m3", "fx_spi_ml", true);
    assert_eq!(refusal(compile_with(&fx, &text)).0, "C51003");
}

#[test]
fn distinct_selects_with_no_common_mode_set_the_join() {
    let c = compile(&board("fx_spi_m0", "fx_spi_m3", false)).expect("compiles");
    assert!(c.skipped.contains(&JOIN.to_owned()), "{:?}", c.skipped);
    assert!(unproved_e10(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn a_target_with_no_mode_is_unproved_missing_fact() {
    let c = compile(&board("fx_spi_m0", "fx_spi_nomode", true)).expect("compiles");
    assert_eq!(
        unproved_e10(&c),
        ["unproved: missing_fact u5.spi.mode"],
        "{:?}",
        c.erc
    );
}

#[test]
fn differing_modes_with_no_select_pin_are_unproved_missing_fact() {
    let fx = FX.replacen("mode: 3, cs: cs_n", "mode: 3", 1);
    let c = compile_with(&fx, &board("fx_spi_m0", "fx_spi_m3", true)).expect("compiles");
    assert_eq!(
        unproved_e10(&c),
        ["unproved: missing_fact u5.spi.cs"],
        "{:?}",
        c.erc
    );
}

#[test]
fn a_mode_outside_zero_to_three_is_c53125() {
    for bad in ["4", "-1", "[0, 4]"] {
        let fx = FX.replacen("mode: 3, cs: cs_n", &format!("mode: {bad}, cs: cs_n"), 1);
        let (code, message, _) = refusal(compile_with(&fx, &board("fx_spi_m0", "fx_spi_m3", true)));
        assert_eq!(code, "C53125", "{bad}: {message}");
        for want in ["`spi`", "`mode`", "0..=3"] {
            assert!(message.contains(want), "{bad}: {message}");
        }
    }
}

#[test]
fn spi_mode_fraction_is_r10201() {
    let fx = FX.replacen("mode: 3, cs: cs_n", "mode: 1.5, cs: cs_n", 1);
    let (code, message, _) = refusal(compile_with(&fx, &board("fx_spi_m0", "fx_spi_m3", true)));
    assert_eq!(code, "R10201", "{message}");
}
