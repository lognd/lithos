//! E4 `C50401 rail_source` for the sources a reader can count, and the `rail .. from [..]` list
//! form (cuprite 7.3 Objects, 7.5 E4; decision N14-C166), beyond the corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

const PORT: &str = "{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: \"bench supply, case fixture\") }";

/// One board of the fixture parts. Body line `k` is line `12 + k` of the source.
fn board(body: &str) -> String {
    // the second port's `vin` is a required role: left to `nc` unless the body uses it
    let nc = if body.contains("j2.vin") {
        ""
    } else {
        " unused { j2.vin }: nc;"
    };
    format!(
        r#"use lib.fx.fx_load;
use lib.fx.fx_reg50;
use lib.fx.fx_diode_cc;
use lib.fx.fx_load5;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port j1: Power.dc.in {PORT}
  port j2: Power.dc.in {PORT}
  part ld: fx_load;{nc}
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
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let at = format!("{}:{}", j["span"]["line"], j["span"]["col"]);
    (text(&j["code"]), text(&j["message"]), at)
}

const GROUNDS: &str = "ref gnd: ground { j1.gnd, j2.gnd, ld.gnd }\n  ";

#[test]
fn rail_extra_source_refuses_a_port_source_role_that_from_does_not_list() {
    let body = format!("{GROUNDS}rail v3v3 from j1.vin {{ j2.vin, ld.vdd }}");
    let (code, message, at) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50401");
    assert_eq!(at, "14:8", "{message}");
    for want in ["v3v3", "j1.vin", "j2.vin", "exactly one source"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn rail_extra_source_accepts_a_single_source_and_an_arbitrated_list() {
    let one = format!("{GROUNDS}rail v3v3 from j1.vin {{ ld.vdd }}");
    assert!(compile(&board(&one)).is_ok());
    let listed = format!("{GROUNDS}rail v3v3 from [j1.vin, j2.vin] arbitrated_by ld {{ ld.vdd }}");
    assert!(compile(&board(&listed)).is_ok());
}

/// Decision N14-C177 (reverses N14-C166): a list of port roles is no diode-OR (7.3), so it is
/// refused, naming the rule and the entry; the bare tie of two supplies is the backfeed hazard.
#[test]
fn rail_port_role_list_is_refused_naming_the_rule() {
    let body = format!("{GROUNDS}rail v3v3 from [j1.vin, j2.vin] {{ ld.vdd }}");
    let (code, message, at) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50401");
    assert_eq!(at, "14:8", "{message}");
    for want in ["v3v3", "j1.vin", "or_entry_not_diode", "diode cathode"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn rail_single_entry_port_list_is_not_a_list_of_roles() {
    let body = format!("{GROUNDS}rail v3v3 from [j1.vin] {{ ld.vdd }}");
    assert!(compile(&board(&body)).is_ok());
}

#[test]
fn rail_extra_source_counts_a_power_out_pin_of_a_part() {
    let part = "part u1: fx_reg50; unused { u1.in, u1.gnd }: nc;\n  ";
    let bare = format!("{part}{GROUNDS}rail v3v3 from j1.vin {{ u1.out, ld.vdd }}");
    let (code, message, at) = refusal(compile(&board(&bare)));
    assert_eq!(code, "C50401");
    assert_eq!(at, "15:8", "{message}");
    assert!(message.contains("u1.out"), "{message}");
    // the regulator output as the one source is the ordinary rail
    let own =
        format!("{part}{GROUNDS}unused {{ j1.vin }}: nc;\n  rail v3v3 from u1.out {{ ld.vdd }}");
    assert!(compile(&board(&own)).is_ok());
}

#[test]
fn rail_extra_source_counts_a_source_that_is_not_the_first_entry_of_a_list() {
    let part = "part u1: fx_reg50; unused { u1.in, u1.gnd }: nc;\n  ";
    let body = format!(
        "{part}{GROUNDS}rail v3v3 from [j1.vin, j2.vin] arbitrated_by ld {{ u1.out, ld.vdd }}"
    );
    let (code, message, _) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50401");
    assert!(message.contains('3'), "{message}");
}

#[test]
fn rail_list_conduct_places_every_entry_once() {
    let body = format!(
        "{GROUNDS}rail v3v3 from [j1.vin, j2.vin] arbitrated_by ld {{ ld.vdd }}\n  net n: push_pull {{ j2.vin }}"
    );
    let Err(Failure::NotBuilt { what, .. }) = compile(&board(&body)) else {
        panic!("a pin in two member lists is not built");
    };
    assert!(
        what.contains("j2.vin") && what.contains("two member lists"),
        "{what}"
    );
}

#[test]
fn rail_list_form_is_noted_when_the_entries_are_not_shown_exclusive() {
    let body = format!("{GROUNDS}rail v3v3 from [j1.vin, j2.vin] arbitrated_by ld {{ ld.vdd }}");
    let out = compile(&board(&body)).expect("a listed rail compiles");
    assert!(
        out.skipped.iter().any(|s| s == "rail_source"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn rail_source_unread_names_a_rail_whose_diode_anode_is_on_no_rail() {
    let body = "rail v5 from [d1.k] { ld.vdd }\n  ref gnd: ground { j1.gnd, j2.gnd, ld.gnd }";
    let body = format!("part d1: fx_diode_cc;\n  unused {{ d1.a1, d1.a2, j1.vin }}: nc;\n  {body}");
    let out = compile(&board(&body)).expect("a diode-OR is not refused here");
    assert!(
        out.skipped.iter().any(|s| s == "rail_source"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn rail_source_unread_leaves_a_counted_rail_unnamed() {
    let body = format!("{GROUNDS}rail v3v3 from j1.vin {{ ld.vdd }}");
    let out = compile(&board(&body)).expect("one source");
    assert!(
        !out.skipped.iter().any(|s| s == "rail_source"),
        "{:?}",
        out.skipped
    );
}

const DIODES: &str = "part d1: fx_diode_cc;\n  part d2: fx_diode_cc;\n  ref gnd: ground { j1.gnd, j2.gnd, ld.gnd }\n  rail va from j1.vin { d1.a1, d2.a1 }\n  rail vb from j2.vin { d1.a2, d2.a2 }\n  ";

#[test]
fn rail_list_entry_that_is_no_diode_is_refused_with_its_note() {
    let part = "part u1: fx_reg50; unused { u1.in, u1.gnd }: nc;\n  ";
    let body = format!("{part}{DIODES}rail v5 from [u1.out, d1.k] {{ ld.vdd }}");
    let (code, message, at) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50401");
    assert_eq!(at, "19:8", "{message}");
    for want in ["v5", "or_entry_not_diode", "u1.out", "is no diode cathode"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn rail_list_of_diode_cathodes_is_not_refused() {
    let body = format!("{DIODES}rail v5 from [d1.k, d2.k] {{ ld.vdd }}");
    let out = compile(&board(&body)).expect("a diode-OR list");
    assert!(
        out.skipped.iter().any(|s| s == "rail_source"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn rail_list_with_arbitrated_by_names_any_entry() {
    let part = "part u1: fx_reg50; unused { u1.in, u1.gnd }: nc;\n  ";
    let body = format!(
        "{part}{DIODES}unused {{ d2.k }}: nc;\n  rail v5 from [u1.out, d1.k] arbitrated_by u1 {{ ld.vdd }}"
    );
    assert!(compile(&board(&body)).is_ok());
}

#[test]
fn common_cathode_named_without_a_list_is_refused_with_its_count() {
    let body = format!("{DIODES}rail v5 from d1.k {{ ld.vdd }}");
    let (code, message, at) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50401");
    assert_eq!(at, "18:8", "{message}");
    for want in ["v5", "d1.k", "2 elements"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn common_cathode_in_a_list_is_the_diode_or() {
    let body = format!("{DIODES}unused {{ d2.k }}: nc;\n  rail v5 from [d1.k] {{ ld.vdd }}");
    assert!(compile(&board(&body)).is_ok());
}

#[test]
fn common_cathode_with_one_anode_on_a_rail_is_one_source() {
    let body = "part d1: fx_diode_cc;\n  unused { d1.a2 }: nc;\n  ref gnd: ground { j1.gnd, j2.gnd, ld.gnd }\n  rail va from j1.vin { d1.a1 }\n  rail v5 from d1.k { ld.vdd }";
    assert!(compile(&board(body)).is_ok());
}

#[test]
fn member_cathode_with_its_anode_on_another_rail_is_an_unnamed_source() {
    let body = format!("{DIODES}rail v5 from [d1.k] {{ d2.k, ld.vdd }}");
    let (code, message, _) = refusal(compile(&board(&body)));
    assert_eq!(code, "C50401");
    for want in ["v5", "d1.k", "d2.k", "exactly one source"] {
        assert!(message.contains(want), "{message}");
    }
}

const CATCH_REFUSE: &str = include_str!(
    "../../../../conformance/cuprite/C50401_rail_source__catch_diode/refuse/src/board.cup"
);
const CATCH_ACCEPT: &str = include_str!(
    "../../../../conformance/cuprite/C50401_rail_source__catch_diode/accept/src/board.cup"
);

/// The case board under the three `use` lines the corpus run adds (three lines on top).
fn catch(board: &str) -> String {
    format!("use lib.fx.fx_buck_async;\nuse lib.fx.fx_diode;\nuse lib.fx.fx_load5;\n{board}")
}

#[test]
fn inductor_behind_a_net_with_a_rail_anode_diode_is_no_source() {
    let (code, message, at) = refusal(compile(&catch(CATCH_REFUSE)));
    assert_eq!(code, "C50401");
    assert_eq!(at, "17:8", "{message}");
    for want in ["v5", "from_not_source", "l1.p2", "d1.k"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn inductor_behind_a_catch_diode_on_a_ground_stays_unchecked() {
    let out = compile(&catch(CATCH_ACCEPT)).expect("a switch node with a catch diode");
    assert!(
        out.skipped.iter().any(|s| s == "rail_source"),
        "{:?}",
        out.skipped
    );
}

const UNRAILED_REFUSE: &str =
    include_str!("../../../../conformance/cuprite/C50402_power_in_unrailed/refuse/src/board.cup");
const UNRAILED_ACCEPT: &str =
    include_str!("../../../../conformance/cuprite/C50402_power_in_unrailed/accept/src/board.cup");

/// The case board under the one `use` line the corpus run adds.
fn unrailed(board: &str) -> String {
    format!("use lib.fx.fx_load;\n{board}")
}

#[test]
fn power_in_pin_on_a_net_and_no_rail_is_refused_at_the_pin() {
    let (code, message, at) = refusal(compile(&unrailed(UNRAILED_REFUSE)));
    assert_eq!(code, "C50402");
    assert_eq!(at, "14:27", "{message}");
    for want in ["vdd", "ld", "Connect it to a rail"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn power_in_pin_on_a_rail_is_not_refused() {
    assert!(compile(&unrailed(UNRAILED_ACCEPT)).is_ok());
}

const DNC_REFUSE: &str =
    include_str!("../../../../conformance/cuprite/C50102_dnc_connected/refuse/src/board.cup");

/// The case board under the two `use` lines the corpus run adds.
fn dnc(board: &str) -> String {
    format!("use lib.fx.fx_dnc;\nuse lib.fx.fx_in;\n{board}")
}

#[test]
fn dnc_pin_on_a_net_is_refused_at_the_pin_with_its_net() {
    let (code, message, at) = refusal(compile(&dnc(DNC_REFUSE)));
    assert_eq!(code, "C50102");
    assert_eq!(at, "10:32", "{message}");
    for want in ["dnc1", "u", "n", "Disconnect it"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn dnc_pin_left_off_every_net_is_not_refused() {
    let board = DNC_REFUSE.replace(", u.dnc1 }", " }");
    assert!(compile(&dnc(&board)).is_ok());
}

const SPLIT_REFUSE: &str =
    include_str!("../../../../conformance/cuprite/C50103_internal_node_split/refuse/src/board.cup");
const SPLIT_ACCEPT: &str =
    include_str!("../../../../conformance/cuprite/C50103_internal_node_split/accept/src/board.cup");

/// The case board under the `use` lines the corpus run adds.
fn split(board: &str) -> String {
    format!("use lib.fx.fx_nfet_so8;\nuse lib.fx.fx_out;\n{board}")
}

#[test]
fn join_set_on_two_lists_is_refused_at_the_later_pin() {
    let (code, message, at) = refusal(compile(&split(SPLIT_REFUSE)));
    assert_eq!(code, "C50103");
    assert_eq!(at, "12:50", "{message}");
}

#[test]
fn join_set_message_names_both_pins_and_nets() {
    let (_, message, _) = refusal(compile(&split(SPLIT_REFUSE)));
    for want in ["d1", "d4", "sw", "gnd", "q1"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn join_set_on_one_net_is_not_refused() {
    assert!(compile(&split(SPLIT_ACCEPT)).is_ok());
}
