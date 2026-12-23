//! E10 `C51001 bus_conflict` from weighted address straps and the `i2c_target` reader (cuprite
//! 7.3b, 7.5, decisions N14-L909, N14-L910): the 7-bit address is `addr` plus the weight of each
//! `strap` pin held high; a bad `addr` or weight is `C53125 facet_value_out_of_range`, a string
//! `addr` or a list `strap` is `R10201 syntax_unexpected`.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// The held level of one address pin: a strap resistor to the rail, to ground, or both.
#[derive(Clone, Copy)]
enum Pin {
    High,
    Low,
    Open,
}

/// One I2C bus: controller `u2`, the weighted target `u3` (`fx_i2c_t4`, pins `a0` and `a1`) and
/// the fixed target `u4` (`fx_i2c_t42`, address 0x42).
fn board(a0: Pin, a1: Pin) -> String {
    let mut ground = vec!["j1.gnd".to_string()];
    let mut rail = vec!["r_sda.p1".to_string(), "r_scl.p1".to_string()];
    let mut nets = Vec::new();
    let mut probes = Vec::new();
    let mut parts = Vec::new();
    // a pin held both ways (`Pin::Open`) has two resistors on its net, one to each side
    for (name, level) in [("a0", a0), ("a1", a1)] {
        let sides: &[(&str, bool)] = match level {
            Pin::High => &[("", true)],
            Pin::Low => &[("", false)],
            Pin::Open => &[("", false), ("x", true)],
        };
        let mut members = vec![format!("u3.{name}")];
        for (suffix, high) in sides {
            let list = if *high { &mut rail } else { &mut ground };
            list.push(format!("r_{name}{suffix}.p2"));
            members.push(format!("r_{name}{suffix}.p1"));
            parts.push(format!(
                "  part r_{name}{suffix}: generic.resistor {{ r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }}\n"
            ));
        }
        nets.push(format!(
            "  net u3_{name}: strap {{ {} }}\n",
            members.join(", ")
        ));
        probes.push(format!(
            "  testpoint tp_{name}: Probe {{ net: u3_{name}, class: .pad, side: .top }}\n"
        ));
    }
    let (ground, rail) = (ground.join(", "), rail.join(", "));
    let (nets, probes, parts) = (nets.concat(), probes.concat(), parts.concat());
    format!(
        r#"use lib.fx.fx_i2c_c;
use lib.fx.fx_i2c_t4;
use lib.fx.fx_i2c_t42;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t4;
  part u4: fx_i2c_t42;
  part r_sda: generic.resistor {{ r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }}
  part r_scl: generic.resistor {{ r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }}
{parts}  port j1: Power.dc.in {{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }}
  ref gnd: ground {{ {ground} }}
  rail v3v3 from j1.vin {{ {rail} }}
  testpoint tp_3v3: Probe {{ net: v3v3, class: .pogo, side: .bottom }}
  testpoint tp_gnd: Probe {{ net: gnd, class: .pogo, side: .bottom }}
  net sda1: open_drain {{ u2.sda as i2c1.sda, u3.sda, u4.sda, r_sda.p2 }}
  net scl1: open_drain {{ u2.scl as i2c1.scl, u3.scl, u4.scl, r_scl.p2 }}
{nets}  parasitic sda1 {{ c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }}
  parasitic scl1 {{ c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }}
  testpoint tp_sda: Probe {{ net: sda1, class: .pad, side: .top, bandwidth: 100MHz }}
  testpoint tp_scl: Probe {{ net: scl1, class: .pad, side: .top, bandwidth: 100MHz }}
{probes}}}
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

/// The refusal of the weighted target's facet row `from` rewritten to `to`.
fn facet_refusal(from: &str, to: &str) -> (String, String) {
    let fx = FX.replacen(from, to, 1);
    assert_ne!(fx, FX, "{from} is not in the fixture");
    refusal(compile_with(&fx, &board(Pin::Low, Pin::High)))
}

const T4: &str = "addr: 0x40, strap: { a0: 1, a1: 2 }";

#[test]
fn a_weighted_target_on_the_address_of_a_fixed_target_is_refused() {
    // a0 low, a1 high: 0x40 + 2 = 0x42, the address of u4
    let (code, message) = refusal(compile_with(FX, &board(Pin::Low, Pin::High)));
    assert_eq!(code, "C51001");
    for want in ["i2c1", "0x42", "u3", "u4"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_weighted_target_off_the_fixed_address_is_accepted() {
    // a0 and a1 high: 0x40 + 1 + 2 = 0x43
    let c = compile_with(FX, &board(Pin::High, Pin::High)).expect("compiles");
    assert!(
        c.erc.unproved.iter().all(|(row, _)| row != "E10"),
        "{:?}",
        c.erc
    );
}

#[test]
fn an_address_pin_held_by_nothing_is_unproved_missing_fact() {
    let c = compile_with(FX, &board(Pin::Low, Pin::Open)).expect("compiles");
    let e10: Vec<&str> = c
        .erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E10")
        .map(|(_, why)| why.as_str())
        .collect();
    assert_eq!(e10, ["unproved: missing_fact u3.a1"], "{:?}", c.erc);
}

#[test]
fn an_addr_above_0x7f_is_c53125() {
    let (code, message) = facet_refusal(T4, "addr: 0x80, strap: { a0: 1, a1: 2 }");
    assert_eq!(code, "C53125", "{message}");
    for want in ["fx_i2c_t4", "i2c_target", "addr", "0x80"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_reachable_address_above_0x7f_is_c53125() {
    // 0x7E + 1 + 2 = 0x81
    let (code, message) = facet_refusal(T4, "addr: 0x7E, strap: { a0: 1, a1: 2 }");
    assert_eq!(code, "C53125", "{message}");
    assert!(message.contains("0x81"), "{message}");
}

#[test]
fn a_weight_below_one_is_c53125() {
    let (code, message) = facet_refusal(T4, "addr: 0x40, strap: { a0: 0, a1: 2 }");
    assert_eq!(code, "C53125", "{message}");
    assert!(message.contains("strap.a0"), "{message}");
}

#[test]
fn an_addr_string_is_r10201() {
    let (code, message) = facet_refusal(T4, "addr: \"0x40 + a0\", strap: { a0: 1, a1: 2 }");
    assert_eq!(code, "R10201", "{message}");
}

#[test]
fn a_strap_list_is_r10201() {
    let (code, message) = facet_refusal(T4, "addr: 0x40, strap: [a0, a1]");
    assert_eq!(code, "R10201", "{message}");
}

#[test]
fn a_fractional_weight_is_r10201() {
    let (code, message) = facet_refusal(T4, "addr: 0x40, strap: { a0: 1.5, a1: 2 }");
    assert_eq!(code, "R10201", "{message}");
}
