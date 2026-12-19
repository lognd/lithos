//! Per-pin level facts, `role`, `gate_out_state` and the per-state `pins` key of a facet
//! (cuprite 7.3b; decisions N14-C194, N14-L623). The reader only carries text; it states no
//! diagnostic of its own beyond the shared `R10201 syntax_unexpected`.

use cuprite_front::{Facet, Failure, Source, read_facets};
use regolith_diag::{Registry, render_json};

const HEAD: &str = r#"mpn: "X", maker: "m", package: "P", origin: .assumed, author: "t""#;

fn try_facet(class: &str, pins: &str, extra: &str) -> Result<Vec<Facet>, Failure> {
    let text = format!(
        "facet f {{ {HEAD}, class: {class}, pins: {{ {pins} }}, {extra} }} source datasheet(page: 1, table: \"t\")\n"
    );
    read_facets(Source {
        path: "f.cupp",
        text: &text,
    })
}

fn facet(class: &str, pins: &str, extra: &str) -> Facet {
    let mut all = try_facet(class, pins, extra).expect("a facet");
    assert_eq!(all.len(), 1);
    all.remove(0)
}

fn code(r: Result<Vec<Facet>, Failure>) -> String {
    match r {
        Err(Failure::User(d)) => {
            let j = render_json(&d[0], Registry::builtin()).expect("registered");
            j["code"].as_str().unwrap_or_default().to_owned()
        }
        other => panic!("expected a registered refusal, got {other:?}"),
    }
}

const LEVELS: &str = "o: { pads: [1], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V, ioh: 8mA, iol: 8mA, vih_min: 2.3V, vil_max: 1.0V, reset: high_z }";

#[test]
fn pin_row_carries_voh_vil_vih_ioh() {
    let a = facet("mcu", LEVELS, "").pin_attrs["o"].clone();
    assert_eq!(a.voh_min, "2.4V");
    assert_eq!(a.vil_max, "1.0V");
    assert_eq!(a.vih_min, "2.3V");
    assert_eq!(a.ioh, "8mA");
    // the pre-existing facts stay as they were
    assert_eq!(a.sink.vol_max, "0.4V");
    assert_eq!(a.sink.iol, "8mA");
    assert_eq!(a.drive, "push_pull");
}

#[test]
fn pin_row_carries_gate_out_state_per_power_state() {
    let row = "g: { pads: [1], kind: signal, gate_out_state: { unpowered: .low, uvlo: .low, reset: .hiz } }";
    let a = facet("gate_driver", row, "").pin_attrs["g"].clone();
    assert_eq!(a.gate_out_state["unpowered"], ".low");
    assert_eq!(a.gate_out_state["uvlo"], ".low");
    assert_eq!(a.gate_out_state["reset"], ".hiz");
    assert_eq!(a.gate_out_state.len(), 3);
}

#[test]
fn a_gate_out_state_level_word_outside_low_high_hiz_is_refused() {
    let row = "g: { pads: [1], kind: signal, gate_out_state: { reset: .floating } }";
    assert_eq!(code(try_facet("gate_driver", row, "")), "R10201");
}

#[test]
fn a_gate_out_state_level_without_leading_dot_is_refused() {
    let row = "g: { pads: [1], kind: signal, gate_out_state: { reset: low } }";
    assert_eq!(code(try_facet("gate_driver", row, "")), "R10201");
}

#[test]
fn pin_row_state_pins_key_per_state() {
    let extra = "power_states: { run: { vdd: 1mA..=12mA, pins: held }, stop: { vdd: 0uA..=50uA, pins: reset }, \
                 off: { vdd: 0uA..=1uA, pins: { held: [a], reset: [b], high_z: [c, d] } }, bare: { vdd: 0uA..=1uA } }";
    let pins = "a: { pads: [1], kind: signal }, b: { pads: [2], kind: signal }, c: { pads: [3], kind: signal }, d: { pads: [4], kind: signal }";
    let f = facet("mcu", pins, extra);
    assert_eq!(f.power_states, ["run", "stop", "off", "bare"]);
    assert_eq!(f.state_pins["run"].word, "held");
    assert_eq!(f.state_pins["stop"].word, "reset");
    let off = &f.state_pins["off"];
    assert_eq!(off.word, "");
    assert_eq!(off.held, ["a"]);
    assert_eq!(off.reset, ["b"]);
    assert_eq!(off.high_z, ["c", "d"]);
    // a state with no `pins` key has no entry: never a default
    assert!(!f.state_pins.contains_key("bare"));
}

#[test]
fn a_state_pins_word_or_value_that_is_not_the_form_is_refused() {
    let pins = "a: { pads: [1], kind: signal }";
    for bad in ["pins: bogus", "pins: 1mA..=2mA", "pins: { floaty: [a] }"] {
        let extra = format!("power_states: {{ run: {{ {bad} }}, stop: {{ vdd: 0uA..=1uA }} }}");
        assert_eq!(code(try_facet("mcu", pins, &extra)), "R10201", "{bad}");
    }
}

#[test]
fn pin_row_role_enable_is_carried() {
    let row = "en: { pads: [3], kind: signal, role: enable, vih_min: 1.2V, vil_max: 0.4V, reset: high_z }";
    let a = facet("regulator", row, "").pin_attrs["en"].clone();
    assert_eq!(a.role, "enable");
}

#[test]
fn absent_keys_leave_defaults_empty() {
    let f = facet(
        "mcu",
        "p: { pads: [1], kind: signal, drive: push_pull }",
        "",
    );
    let a = &f.pin_attrs["p"];
    assert!(a.voh_min.is_empty() && a.vil_max.is_empty() && a.vih_min.is_empty());
    assert!(a.ioh.is_empty() && a.role.is_empty());
    assert!(a.gate_out_state.is_empty());
    assert!(f.state_pins.is_empty());
    // a pin row with no attribute key at all still has no attribute entry
    let bare = facet("mcu", "p: { pads: [1] }", "");
    assert!(!bare.pin_attrs.contains_key("p"));
}

#[test]
fn unknown_pin_key_is_still_accepted() {
    let row = "p: { pads: [1], kind: signal, future_key: 3mA..=4mA, abs_max: { lo: -0.3V, hi: 0.3V }, drive: push_pull }";
    let f = facet("mcu", row, "");
    assert_eq!(f.pin_attrs["p"].drive, "push_pull");
    assert_eq!(f.pins, ["p"]);
}
