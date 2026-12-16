//! The CU-B7 firing rules (`C53816 one_shot_unsafe`) beyond the corpus cases: the tracer through
//! a series resistor, the `firmware_absent` level of a gate, and what the solve leaves unread.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

fn packages() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "lib.fx",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp"),
        ),
        (
            "lib.pyro",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.pyro/facets.cupp"),
        ),
    ]
}

/// One board: the two firing channels, `parts` and `nets` as written by the case.
fn board(parts: &str, nets: &str) -> String {
    format!(
        r#"use lib.fx.fx_out;
use lib.fx.fx_od;
use lib.pyro.fx_pyro_fet;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port vp: Power.dc.in {{ v_oc: 4.5Vdc..=5.5Vdc, i: 0A..=2A, transient: none(because: "case fixture") }}
  port pyro1: OneShot.out {{ r_bridge: 0.9ohm..=1.6ohm, i_no_fire: 200mA, i_all_fire: 800mA, t_fire: 0ms..=10ms, transient: none(because: "case fixture") }}
  part q_fire: fx_pyro_fet;
  part q_arm: fx_pyro_fet;
  {parts}
  rail vbat from vp.vin {{ q_fire.d }}
  net n_load_a: analog {{ q_fire.s, pyro1.fire }}
  net n_load_b: analog {{ pyro1.rtn, q_arm.d }}
  ref gnd: ground {{ vp.gnd, q_arm.s }}
  {nets}
  inst pyro_a = std.one_shot(load: pyro1, fire: q_fire, arm: q_arm, sense: none(because: "case fixture")) source "case fixture";
  require one_shot pyro_a: interlocked(pyro_a) source "case fixture" proved_by quartzite:fc.pyro;
}}
"#
    )
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let pk = packages();
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(name, text)| (*name, Source { path: name, text }))
        .collect();
    let source = Source {
        path: "src/board.cup",
        text,
    };
    compile_board(source, &facets)
}

/// The rendered message of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    (
        j["code"].as_str().unwrap_or_default().to_owned(),
        j["message"].as_str().unwrap_or_default().to_owned(),
    )
}

#[test]
fn a_driver_behind_a_series_resistor_still_closes_both() {
    let parts = r#"part d_fire: fx_out;
  part r_g: generic.resistor { r: 100ohm +/- 5%, size: 0402 } source "case fixture""#;
    let nets = "net g_a: push_pull { d_fire.o, r_g.p1, q_arm.g }\n  net g_f: push_pull { r_g.p2, q_fire.g }";
    let (code, message) = refusal(compile(&board(parts, nets)));
    assert_eq!(code, "C53816");
    assert!(
        message.contains("single_point: driver d_fire.o"),
        "{message}"
    );
}

#[test]
fn floating_gates_at_rest_close_both_channels_with_no_pull() {
    let parts = "part d_fire: fx_od;\n  part d_arm: fx_od;";
    let nets =
        "net g_f: open_drain { d_fire.o, q_fire.g }\n  net g_a: open_drain { d_arm.o, q_arm.g }";
    let (code, message) = refusal(compile(&board(parts, nets)));
    assert_eq!(code, "C53816");
    assert!(
        message.contains("in case firmware_absent with no element held open"),
        "{message}"
    );
}

#[test]
fn a_pull_down_holds_the_channels_open_at_rest() {
    let parts = "part d_fire: fx_od;\n  part d_arm: fx_od;";
    let nets = "net g_f: open_drain { d_fire.o pull(down), q_fire.g }\n  net g_a: open_drain { d_arm.o pull(down), q_arm.g }";
    let out = compile(&board(parts, nets)).expect("accepted");
    assert!(out.skipped.iter().all(|s| !s.starts_with("one_shot_solve")));
}

#[test]
fn a_user_arm_switch_with_no_channel_facts_leaves_the_solve_unread() {
    let parts = "part d_fire: fx_out;";
    let nets = "net g_f: push_pull { d_fire.o, q_fire.g }\n  net g_a: push_pull { q_arm.g }";
    let out = compile(&board(parts, nets)).expect("accepted");
    // the arm gate has no driver: it floats, so both levels are possible, never a refusal
    assert!(out.skipped.iter().all(|s| !s.starts_with("one_shot_solve")));
}
