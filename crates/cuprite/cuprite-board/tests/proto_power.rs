//! E4 on the `power` role of a project proto (cuprite 7.5 E4, 7.6, decision N14-L907): a role
//! with no `from` is `unproved: missing_fact <port>.<role>.from` and counts as no source; a role
//! with `from: any` is a source unless the rail's `from` names it; a role whose `from` names the
//! other face is a source, and a role on the face `from` names is a load.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

const BAND: &str = "{ i: 0mA..=100mA, transient: none(because: \"bench supply, case fixture\") }";

/// A board with a stacking proto whose `v5` role is written `role`, one port `s` of `face`, and
/// the rail line `rail`.
fn board(role: &str, face: &str, rail: &str) -> String {
    format!(
        r#"use lib.fx.fx_load5;
proto Stack {{
  electrical {{
    faces: [up, down],
    roles: {{ v5: {{ kind: power{role} }}, gnd: {{ kind: ground }} }},
  }}
}}

board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load5;
  port j1: Power.dc.in {{ v_oc: 4.8Vdc..=5.2Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }}
  port s: Stack.{face} {BAND}
  ref gnd: ground {{ j1.gnd, s.gnd, ld.gnd }}
  {rail}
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

fn e4(c: &Compiled) -> Vec<&str> {
    c.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E4")
        .map(|(_, why)| why.as_str())
        .collect()
}

fn refusal(r: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = r else {
        panic!("expected a refusal");
    };
    let j = render_json(&ds[0], Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    (text(&j["code"]), text(&j["message"]))
}

#[test]
fn a_power_role_with_no_from_leaves_e4_unproved_naming_the_role() {
    let c = compile(&board("", "up", "rail v5 from j1.vin { s.v5, ld.vdd }")).expect("compiles");
    assert_eq!(e4(&c), ["unproved: missing_fact s.v5.from"]);
}

#[test]
fn a_power_role_with_no_from_may_not_follow_a_rails_from() {
    let c = compile(&board(
        "",
        "up",
        "unused { j1.vin }: nc; rail v5 from s.v5 { ld.vdd }",
    ))
    .expect("compiles");
    assert_eq!(e4(&c), ["unproved: missing_fact s.v5.from"]);
}

#[test]
fn a_power_role_that_states_from_leaves_e4_alone() {
    let load = board(", from: up", "up", "rail v5 from j1.vin { s.v5, ld.vdd }");
    assert!(e4(&compile(&load).expect("compiles")).is_empty());
}

#[test]
fn from_any_is_a_source_the_rails_from_does_not_name() {
    let text = board(", from: any", "up", "rail v5 from j1.vin { s.v5, ld.vdd }");
    let (code, message) = refusal(compile(&text));
    assert_eq!(code, "C50401");
    assert!(message.contains("s.v5"), "{message}");
}

#[test]
fn from_any_named_by_the_rails_from_is_that_source() {
    let text = board(
        ", from: any",
        "up",
        "unused { j1.vin }: nc; rail v5 from s.v5 { ld.vdd }",
    );
    let c = compile(&text).expect("compiles");
    assert!(e4(&c).is_empty());
}

#[test]
fn a_role_from_the_other_face_is_a_source_and_on_its_own_face_a_load() {
    let rail = "rail v5 from j1.vin { s.v5, ld.vdd }";
    let (code, message) = refusal(compile(&board(", from: down", "up", rail)));
    assert_eq!(code, "C50401");
    assert!(message.contains("s.v5"), "{message}");
    let load = compile(&board(", from: down", "down", rail)).expect("a load compiles");
    assert!(e4(&load).is_empty());
}
