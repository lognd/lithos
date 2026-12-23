//! E12 `C51201 ground_reference` beyond the corpus cases (cuprite 7.5, decision N14-L508): the
//! reference set of a net, the join by `bond` only, the carrier rows of `Compiled.erc`.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// A `net_tie` part: no fixture has one. Its pins are not `ground` pins, so it joins nothing.
const TIE: &str = r#"facet nt_2p {
    mpn: none, maker: "fixture", class: net_tie, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
} source datasheet(page: 1, table: "fixture")
"#;

const PORT: &str = "{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: \"bench supply, case fixture\") }";

/// One board of two fixture parts on a port. Body line `k` is line `12 + k`.
fn board(body: &str) -> String {
    format!(
        r#"use lib.fx.fx_out_g;
use lib.fx.fx_in_g;
use lib.tie.nt_2p;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out_g;
  part b: fx_in_g;
  port j1: Power.dc.in {PORT}
  rail v3v3 from j1.vin {{ a.vdd, b.vdd }}
  {body}
}}
"#
    )
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let facets = [
        (
            "lib.fx",
            Source {
                path: "lib.fx",
                text: FX,
            },
        ),
        (
            "lib.tie",
            Source {
                path: "lib.tie",
                text: TIE,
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

/// Code, message and witness of a one-diagnostic refusal.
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

const NET: &str = "net n: push_pull { a.o, b.i }";

#[test]
fn two_unbonded_grounds_on_one_net_are_refused_once() {
    let body =
        format!("ref gnd: ground {{ j1.gnd, a.gnd }}\n  ref agnd: ground {{ b.gnd }}\n  {NET}");
    let (code, message) = refusal(compile(&board(&body)));
    assert_eq!(code, "C51201");
    for want in ["`n`", "gnd", "agnd", "bond"] {
        assert!(message.contains(want), "{message}");
    }
}

const REFS: &str =
    "ref gnd: ground { j1.gnd }\n  ref mid: ground { a.gnd }\n  ref far: ground { b.gnd }";

#[test]
fn one_bond_does_not_join_three_refs() {
    let one = format!("{REFS}\n  bond gnd -> mid at a;\n  {NET}");
    assert_eq!(refusal(compile(&board(&one))).0, "C51201");
}

#[test]
fn a_chain_of_bonds_joins_three_refs() {
    let chain = format!("{REFS}\n  bond gnd -> mid at a;\n  bond far -> mid at a;\n  {NET}");
    let r = compile(&board(&chain));
    assert!(r.is_ok(), "{:?}", r.err());
}

const TIE_BOARD: &str = "part nt: nt_2p;\n  ref gnd: ground { j1.gnd, a.gnd, nt.p1 }\n  ref agnd: ground { b.gnd, nt.p2 }";

/// 7.7: `bond` is the only join. A `net_tie` part on the board whose two pins sit in the two
/// refs, with no `bond` naming it, joins nothing.
#[test]
fn a_net_tie_part_without_a_bond_does_not_join() {
    let body = format!("{TIE_BOARD}\n  {NET}");
    let (code, message) = refusal(compile(&board(&body)));
    assert_eq!(code, "C51201");
    assert!(message.contains("bond"), "{message}");
}

#[test]
fn a_net_tie_part_named_by_a_bond_joins() {
    let body = format!("{TIE_BOARD}\n  {NET}\n  bond gnd -> agnd at nt;");
    let r = compile(&board(&body));
    assert!(r.is_ok(), "{:?}", r.err());
}

#[test]
fn a_net_with_members_in_one_ground_or_none_is_not_refused() {
    let one = format!("ref gnd: ground {{ j1.gnd, a.gnd, b.gnd }}\n  {NET}");
    assert!(compile(&board(&one)).is_ok());
    // b has no ground pin in any ref: it contributes nothing to the reference set of n
    let none = format!("ref gnd: ground {{ j1.gnd, a.gnd }}\n  unused {{ b.gnd }}: nc;\n  {NET}");
    assert!(compile(&board(&none)).is_ok());
}

#[test]
fn a_rail_whose_members_sit_in_two_unbonded_grounds_is_refused() {
    // a and b sit on rail v3v3 and in two unbonded refs, and no net joins them
    let body = "ref gnd: ground { j1.gnd, a.gnd }\n  ref agnd: ground { b.gnd }\n  unused { a.o, b.i }: nc;";
    let (code, message) = refusal(compile(&board(body)));
    assert_eq!(code, "C51201");
    for want in ["v3v3", "gnd", "agnd"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_rail_whose_members_sit_in_bonded_grounds_is_not_refused() {
    let body = "ref gnd: ground { j1.gnd, a.gnd }\n  ref agnd: ground { b.gnd }\n  bond gnd -> agnd at a;\n  unused { a.o, b.i }: nc;";
    let r = compile(&board(body));
    assert!(r.is_ok(), "{:?}", r.err());
}

/// The isolator board: `u5` on `gnd` (side 1) and `gnd_iso` (side 2), `b` on `gnd`, `c` on
/// `gnd_iso`; `body` holds the nets.
fn iso(facet: &str, body: &str) -> String {
    format!(
        r#"use lib.fx.{facet};
use lib.fx.fx_in_g;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: {facet};
  part b: fx_in_g;
  part c: fx_in_g;
  port j1: Power.dc.in {PORT}
  port j2: Power.dc.in {PORT}
  ref gnd: ground {{ j1.gnd, u5.gnd1, b.gnd }}
  ref gnd_iso: ground {{ j2.gnd, u5.gnd2, c.gnd }}
  rail v3v3 from j1.vin {{ u5.vdd1, b.vdd }}
  rail v5_iso from j2.vin {{ u5.vdd2, c.vdd }}
  {body}
}}
"#
    )
}

const SIDES: &str = "net n1: push_pull { u5.a, b.i }\n  net n2: push_pull { u5.b, c.i }";

fn unproved_e12(c: &Compiled) -> Vec<&str> {
    c.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E12")
        .map(|(_, why)| why.as_str())
        .collect()
}

#[test]
fn an_isolator_with_a_v_ref_per_pin_is_read_per_pin_and_proved() {
    let c = compile(&iso("fx_iso_v", SIDES)).expect("compiles");
    assert!(unproved_e12(&c).is_empty(), "{:?}", c.erc);
    assert!(!c.skipped.contains(&"rail_ground_reference".to_owned()));
}

#[test]
fn a_pin_read_against_the_wrong_side_is_refused() {
    let body = "net n2: push_pull { u5.b, b.i }\n  unused { u5.a }: nc;";
    let (code, message) = refusal(compile(&iso("fx_iso_v", body)));
    assert_eq!(code, "C51201");
    for want in ["`n2`", "gnd_iso"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_part_level_v_ref_is_the_default_of_every_pin() {
    // fx_iso_p: v_ref gnd1 for every pin, so `b` on gnd_iso's net `c` is read against gnd
    let body = "net n2: push_pull { u5.b, c.i }\n  unused { u5.a }: nc;";
    let (code, _) = refusal(compile(&iso("fx_iso_p", body)));
    assert_eq!(code, "C51201");
    let ok = "net n1: push_pull { u5.a, b.i }\n  unused { u5.b }: nc;";
    let c = compile(&iso("fx_iso_p", ok)).expect("compiles");
    assert!(unproved_e12(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn two_unbonded_grounds_and_no_v_ref_leave_the_pin_unproved_not_refused() {
    let c = compile(&iso("fx_iso", SIDES)).expect("a part with two grounds is not refused");
    let got = unproved_e12(&c);
    for pin in ["u5.a", "u5.b", "u5.vdd1", "u5.vdd2"] {
        let want = format!("unproved: missing_fact {pin}.v_ref");
        assert!(got.contains(&want.as_str()), "{want} not in {got:?}");
    }
}

#[test]
fn a_rail_member_without_a_v_ref_names_rail_ground_reference_once_and_adds_no_subject() {
    let c = compile(&iso("fx_iso", SIDES)).expect("compiles");
    let named = c
        .skipped
        .iter()
        .filter(|s| s.as_str() == "rail_ground_reference")
        .count();
    assert_eq!(named, 1, "{:?}", c.skipped);
    assert!(c.erc.complete, "the name must not make the netlist incomplete");
}

#[test]
fn a_bond_between_the_two_grounds_makes_the_isolator_one_ground_and_proves_it() {
    let body = format!("{SIDES}\n  bond gnd -> gnd_iso at u5;");
    let c = compile(&iso("fx_iso", &body)).expect("compiles");
    assert!(unproved_e12(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn a_v_ref_that_is_not_a_ground_pin_leaves_the_pin_unproved() {
    let body = "net n1: push_pull { u5.a, b.i }\n  unused { u5.b }: nc;";
    let c = compile(&iso("fx_iso_bad", body)).expect("compiles");
    assert!(
        unproved_e12(&c).contains(&"unproved: missing_fact u5.a.v_ref"),
        "{:?}",
        c.erc
    );
}

#[test]
fn e12_is_never_unproved_and_a_netless_complete_board_has_no_subject() {
    let body = "ref gnd: ground { j1.gnd, a.gnd, b.gnd }\n  unused { a.o, b.i }: nc;";
    let c = compile(&board(body)).expect("compiles");
    assert!(c.erc.complete);
    assert!(
        c.erc.empty_subject.contains(&"E12".to_owned()),
        "{:?}",
        c.erc
    );
    assert!(c.erc.unproved.iter().all(|(row, _)| row != "E12"));
}

#[test]
fn a_board_with_a_net_has_a_subject() {
    let withnet = format!("ref gnd: ground {{ j1.gnd, a.gnd, b.gnd }}\n  {NET}");
    let c = compile(&board(&withnet)).expect("compiles");
    assert!(
        !c.erc.empty_subject.contains(&"E12".to_owned()),
        "{:?}",
        c.erc
    );
}
