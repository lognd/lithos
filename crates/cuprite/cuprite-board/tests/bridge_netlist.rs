//! E26 `C52601 bridge_netlist_mismatch` clauses 1 to 4 beyond the corpus cases (cuprite 7.5,
//! decisions N14-L623, N14-L646, N14-C33): one diagnostic per bridge, a gate resistor in series,
//! a foreign driver on a bridge gate, the switch node of each channel and the `not checked` name
//! of a driver with no `phase_sh` role.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const EXAMPLE: &str =
    include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.example/facets.cupp");
const GENERIC: &str =
    include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp");

/// The gate nets of a correct three-leg bridge, one string each, in channel order.
const GATES: [&str; 6] = [
    "net g_ah: push_pull { drv.gha, q[0].g }",
    "net g_al: push_pull { drv.gla, q[1].g }",
    "net g_bh: push_pull { drv.ghb, q[2].g }",
    "net g_bl: push_pull { drv.glb, q[3].g }",
    "net g_ch: push_pull { drv.ghc, q[4].g }",
    "net g_cl: push_pull { drv.glc, q[5].g }",
];

const POWER: &str = "net vbus: analog { q[0].d, q[2].d, q[4].d, q[0].tab, q[2].tab, q[4].tab }
    ref gnd: ground { rs[0].p2, rs[1].p2, rs[2].p2 }
    net ph_a: analog { q[0].s, q[1].d, q[1].tab, drv.sha }
    net ph_b: analog { q[2].s, q[3].d, q[3].tab, drv.shb }
    net ph_c: analog { q[4].s, q[5].d, q[5].tab, drv.shc }
    net ls_a: analog { q[1].s, rs[0].p1 }
    net ls_b: analog { q[3].s, rs[1].p1 }
    net ls_c: analog { q[5].s, rs[2].p1 }";

/// A board of one bridge `br`: `parts` follow the FETs, `nets` are the nets written.
fn board(driver: &str, parts: &str, nets: &[&str]) -> String {
    let nets = nets.join("\n    ");
    format!(
        "use lib.example.{driver};
use lib.example.fet_40v_2m5;
board t rev a {{
    boundary {{ temp_amb: -20degC..=60degC source \"case fixture\" }}
    derating: none;
    layout: none source \"case fixture\";
    part drv: {driver};
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor {{ r: 5mohm +/- 1%, size: 2512 }}
    {parts}
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source \"SOA\" proved_by quartzite:t.current;
    {nets}
}}
"
    )
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let facets = [
        (
            "lib.example",
            Source {
                path: "lib.example",
                text: EXAMPLE,
            },
        ),
        (
            "lib.generic",
            Source {
                path: "lib.generic",
                text: GENERIC,
            },
        ),
    ];
    compile_board(
        Source {
            path: "src/board.cup",
            text,
        },
        &facets,
    )
}

fn all(extra: &[&str], gates: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = gates.iter().map(|s| (*s).to_owned()).collect();
    v.push(POWER.to_owned());
    v.extend(extra.iter().map(|s| (*s).to_owned()));
    v
}

fn refs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

/// The (code, message, note) triples of a refusal.
fn refusal(out: Result<Compiled, Failure>) -> Vec<(String, String)> {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    ds.iter()
        .map(|d| {
            let j = render_json(d, Registry::builtin()).expect("registered");
            let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
            (text(&j["code"]), text(&j["message"]))
        })
        .collect()
}

#[test]
fn a_correct_bridge_compiles_and_names_no_phase_pin_when_the_driver_has_one() {
    let nets = all(&[], &GATES);
    let c = compile(&board("gate_driver_3ph", "", &refs(&nets))).expect("compiles");
    assert!(
        !c.skipped.iter().any(|s| s.starts_with("bridge_phase_pin")),
        "{:?}",
        c.skipped
    );
}

#[test]
fn two_bad_gates_on_one_bridge_are_one_diagnostic() {
    // N14-C33: the high gate of leg b and the low gate of leg b are swapped, and so are those of
    // leg c; the bridge still reports once.
    let gates = [
        GATES[0],
        GATES[1],
        "net g_bh: push_pull { drv.glb, q[2].g }",
        "net g_bl: push_pull { drv.ghb, q[3].g }",
        "net g_ch: push_pull { drv.glc, q[4].g }",
        "net g_cl: push_pull { drv.ghc, q[5].g }",
    ];
    let nets = all(&[], &gates);
    let ds = refusal(compile(&board("gate_driver_3ph", "", &refs(&nets))));
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].0, "C52601");
    assert!(ds[0].1.contains("br"), "{}", ds[0].1);
}

#[test]
fn a_gate_resistor_in_series_still_reaches_the_driver() {
    // N14-L646: a resistor between the driver output and the gate is a series path.
    let gates = [
        "net g_ah: push_pull { drv.gha, rg.p1 }",
        GATES[1],
        GATES[2],
        GATES[3],
        GATES[4],
        GATES[5],
    ];
    let nets = all(&["net g_ah_f: analog { rg.p2, q[0].g }"], &gates);
    let parts = "part rg: generic.resistor { r: 10ohm +/- 1%, size: 0603 }";
    let r = compile(&board("gate_driver_3ph", parts, &refs(&nets)));
    assert!(r.is_ok(), "{:?}", r.err().map(|_| "refused"));
}

#[test]
fn a_gate_resistor_on_the_wrong_driver_pin_is_refused() {
    let gates = [
        "net g_ah: push_pull { drv.gla, rg.p1 }",
        "net g_al: push_pull { drv.gha, q[1].g }",
        GATES[2],
        GATES[3],
        GATES[4],
        GATES[5],
    ];
    let nets = all(&["net g_ah_f: analog { rg.p2, q[0].g }"], &gates);
    let parts = "part rg: generic.resistor { r: 10ohm +/- 1%, size: 0603 }";
    let ds = refusal(compile(&board("gate_driver_3ph", parts, &refs(&nets))));
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].0, "C52601");
}

#[test]
fn a_driver_with_no_phase_sh_role_names_the_pin_on_the_not_checked_line() {
    let gates = GATES;
    let power = POWER
        .replace(", drv.sha", "")
        .replace(", drv.shb", "")
        .replace(", drv.shc", "");
    let mut nets: Vec<String> = gates.iter().map(|s| (*s).to_owned()).collect();
    nets.push(power);
    let c = compile(&board("gate_driver_3ph_nosh", "", &refs(&nets))).expect("compiles");
    assert!(
        c.skipped.iter().any(|s| s == "bridge_phase_pin:br"),
        "{:?}",
        c.skipped
    );
}

#[test]
fn a_phase_sense_pin_on_another_channels_node_is_refused_once_with_the_note() {
    let power = POWER
        .replace("q[1].tab, drv.sha", "q[1].tab, drv.shb")
        .replace("q[3].tab, drv.shb", "q[3].tab, drv.sha");
    let mut nets: Vec<String> = GATES.iter().map(|s| (*s).to_owned()).collect();
    nets.push(power);
    let ds = refusal(compile(&board("gate_driver_3ph", "", &refs(&nets))));
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].0, "C52601");
    assert!(ds[0].1.contains("phase_sh"), "{}", ds[0].1);
}

#[test]
fn two_legs_on_one_switch_node_are_refused() {
    // N14-L623: the phase node of each channel is distinct.
    let power = POWER
        .replace(
            "net ph_a: analog { q[0].s, q[1].d, q[1].tab, drv.sha }",
            "net ph_a: analog { q[0].s, q[1].d, q[1].tab, q[2].s, q[3].d, q[3].tab, drv.sha, drv.shb }",
        )
        .replace("net ph_b: analog { q[2].s, q[3].d, q[3].tab, drv.shb }\n    ", "");
    let mut nets: Vec<String> = GATES.iter().map(|s| (*s).to_owned()).collect();
    nets.push(power);
    let r = compile(&board("gate_driver_3ph", "", &refs(&nets)));
    let ds = refusal(r);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].0, "C52601");
}
