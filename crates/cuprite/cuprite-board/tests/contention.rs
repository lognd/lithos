//! E3 `C50301 driver_contention` and the `arbitrated_by` clause of a net (cuprite 7.5 E3,
//! decisions N14-C92 and N14-C165), beyond the corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

/// One board of the fixture parts: `body` follows the header lines.
fn board(body: &str) -> String {
    format!(
        r#"use lib.fx.fx_out;
use lib.fx.fx_od;
use lib.fx.fx_in;
use lib.fx.fx_opamp_out;
use lib.fx.fx_ain;
use lib.fx.fx_mcu_af;
use lib.fx.fx_tri;
use lib.fx.fx_buf;
use lib.fx.fx_out_hi;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source "case fixture" }}
  derating: none;
  layout: none source "case fixture";
  power_mode run;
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
    let source = Source {
        path: "src/board.cup",
        text,
    };
    compile_board(source, &facets)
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

const TWO_DRIVERS: &str = "part a: fx_out;\n  part b: fx_out;\n  part c: fx_in;\n  ";

#[test]
fn arbitrated_by_contention_refuses_two_push_pull_drivers_and_the_clause_accepts() {
    let bare = format!("{TWO_DRIVERS}net n: push_pull {{ a.o, b.o, c.i }}");
    let (code, message, at) = refusal(compile(&board(&bare)));
    assert_eq!(code, "C50301");
    // the span is the second driver, after the six `use` lines and five header lines
    assert_eq!(at, "18:27", "{message}");
    for want in ["a.o", "b.o", "n", "arbitrated_by"] {
        assert!(message.contains(want), "{message}");
    }
    for party in ["u9", "quartzite:sensor_fw"] {
        let ok = format!("{TWO_DRIVERS}net n: push_pull arbitrated_by {party} {{ a.o, b.o, c.i }}");
        compile(&board(&ok)).expect("a stated arbiter accepts the net");
    }
}

#[test]
fn arbitrated_by_contention_reads_the_clause_of_its_own_net_only() {
    let body = "part a: fx_out;\n  part b: fx_out;\n  part c: fx_out;\n  part d: fx_out;\n  part e: fx_in;\n  part f: fx_in;\n  net m: push_pull arbitrated_by quartzite:sensor_fw { a.o, b.o, e.i }\n  net n: push_pull { c.o, d.o, f.i }";
    let (code, message, _) = refusal(compile(&board(body)));
    assert_eq!(code, "C50301");
    assert!(
        message.contains("c.o") && message.contains("d.o"),
        "{message}"
    );
}

#[test]
fn arbitrated_by_contention_leaves_open_drain_nets_alone() {
    let od = "part a: fx_od;\n  part b: fx_od;\n  net n: open_drain { a.o, b.o }";
    // wire-OR of open-drain outputs is C50302 territory: no contention, and (N14-C168) a net
    // with no pull is refused as such
    let (code, _, _) = refusal(compile(&board(od)));
    assert_eq!(code, "C50302");
}

#[test]
fn arbitrated_by_contention_leaves_a_single_driver_alone() {
    let one = format!("{TWO_DRIVERS}unused {{ b.o }}: nc;\n  net n: push_pull {{ a.o, c.i }}");
    assert!(compile(&board(&one)).is_ok());
}

const TWO_OPAMPS: &str = "part u1: fx_opamp_out;\n  part u2: fx_opamp_out;\n  part u3: fx_ain;\n  ";

#[test]
fn analog_contention_refuses_two_drive_models_on_one_net() {
    let bare = format!("{TWO_OPAMPS}net aline: analog {{ u1.out, u2.out, u3.i }}");
    let (code, message, at) = refusal(compile(&board(&bare)));
    assert_eq!(code, "C50301");
    assert_eq!(at, "18:31", "{message}");
}

#[test]
fn analog_contention_accepts_a_stated_arbiter() {
    let ok = format!("{TWO_OPAMPS}net aline: analog arbitrated_by u3 {{ u1.out, u2.out, u3.i }}");
    assert!(compile(&board(&ok)).is_ok());
}

#[test]
fn analog_contention_counts_one_drive_model_per_net() {
    let one = format!(
        "{TWO_OPAMPS}net aline: analog {{ u1.out, u3.i }}\n  net bline: analog {{ u2.out }}\n  testpoint tp_b: Probe {{ net: bline, class: .pogo, side: .bottom }}"
    );
    assert!(compile(&board(&one)).is_ok());
}

#[test]
fn arbitrated_by_noted_is_unproved_in_notes_and_not_in_skipped() {
    let ok = format!(
        "{TWO_DRIVERS}net n: push_pull arbitrated_by quartzite:sensor_fw {{ a.o, b.o, c.i }}"
    );
    let out = compile(&board(&ok)).expect("accepted");
    let note = out
        .notes
        .iter()
        .find(|n| n.contains("arbitrated_by"))
        .unwrap_or_else(|| panic!("{:?}", out.notes));
    for want in [
        "quartzite:sensor_fw",
        "net n",
        "unproved",
        "R26301 export_unproved",
    ] {
        assert!(note.contains(want), "{note}");
    }
    assert!(
        !out.skipped.iter().any(|s| s == "arbitrated_by"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn arbitrated_by_noted_keeps_a_rail_clause_in_skipped() {
    // E4 (C50401 supply_back_fed) reads the rail clause; E3 does not
    let body = "port j: Power.dc.in { v_oc: 3.0Vdc..=3.6Vdc, i: 0mA..=100mA, transient: none(because: \"case fixture\") }\n  part a: fx_in;\n  unused { j.gnd }: nc;\n  rail v from j.vin arbitrated_by u9 { a.i }";
    let out = compile(&board(body)).expect("accepted");
    assert!(
        out.skipped.iter().any(|s| s == "arbitrated_by"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn contention_unread_names_a_net_with_an_unread_output_enable_and_never_refuses() {
    // pa7 as spi1.mosi: a peripheral function of a pin with no `drive` row; its direction is
    // not read, so the net is named, not refused
    let body = "part m: fx_mcu_af;\n  part a: fx_out;\n  unused { m.pb9, m.pb7 }: nc;\n  net n: push_pull { m.pa7 as spi1.mosi, a.o }";
    let out = compile(&board(body)).expect("not refused");
    assert!(
        out.skipped.iter().any(|s| s == "driver_contention"),
        "{:?}",
        out.skipped
    );
    assert!(
        out.notes
            .iter()
            .any(|n| n.contains("driver_contention") && n.contains("m.pa7")),
        "{:?}",
        out.notes
    );
}

#[test]
fn contention_unread_counts_a_gpio_out_function_as_a_driver() {
    let two =
        "part m: fx_mcu_af;\n  part a: fx_out;\n  net n: push_pull { m.pb7 as gpio.out, a.o }";
    let (code, _, _) = refusal(compile(&board(two)));
    assert_eq!(code, "C50301");
}

#[test]
fn contention_unread_names_push_pull_pins_that_rest_high_z() {
    // a shared MISO: each slave pin is push-pull but rests high-Z, so a chip select gates it;
    // the enable is not read, so the net is named, not refused
    let body = "part a: fx_tri;\n  part b: fx_tri;\n  part c: fx_in;\n  net n: push_pull { a.o, b.o, c.i }";
    let out = compile(&board(body)).expect("not refused");
    assert!(
        out.skipped.iter().any(|s| s == "driver_contention"),
        "{:?}",
        out.skipped
    );
}

#[test]
fn contention_cause_names_a_net_and_never_a_rail_or_a_placeholder() {
    for (ty, body) in [
        (
            "push_pull",
            format!("{TWO_DRIVERS}net n: push_pull {{ a.o, b.o, c.i }}"),
        ),
        (
            "analog",
            format!("{TWO_OPAMPS}net n: analog {{ u1.out, u2.out, u3.i }}"),
        ),
    ] {
        let (code, message, _) = refusal(compile(&board(&body)));
        assert_eq!(code, "C50301");
        assert!(message.contains("net `n`"), "{ty}: {message}");
        for never in ["rail", "ground", "`-`"] {
            assert!(!message.contains(never), "{ty}: {message}");
        }
    }
}

// N14-L904: E3 reads the enable of a driver at the case points.

/// Two buffers `b1` and `b2` (output enabled while `oe` is low) on net `n` with a reader, a bench
/// port, `extra` lines and the enable nets of `wiring`.
fn buffers(wiring: &str, extra: &str) -> String {
    let rail = if wiring.contains("rail v3v3") {
        ""
    } else {
        "\n  rail v3v3 from j1.vin { }"
    };
    board(&format!(
        "part b1: fx_buf;\n  part b2: fx_buf;\n  part c: fx_in;\n  {extra}\n  \
         port j1: Power.dc.in {{ v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: \"bench supply, case fixture\") }}\n  \
         {wiring}{rail}\n  net n: push_pull {{ b1.y, b2.y, c.i }}\n  unused {{ b1.a, b2.a }}: nc;"
    ))
}

/// The unproved facts of E3 on a compiled board.
fn e3_unproved(c: &Compiled) -> Vec<&str> {
    c.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E3")
        .map(|(_, why)| why.as_str())
        .collect()
}

#[test]
fn tied_enables_of_opposite_levels_are_disjoint() {
    let wiring = "ref gnd: ground { j1.gnd, b1.oe }\n  rail v3v3 from j1.vin { b2.oe }";
    let c = compile(&buffers(wiring, "")).expect("one enabled at a time");
    assert!(e3_unproved(&c).is_empty(), "{:?}", c.erc);
}

#[test]
fn tied_enables_at_the_same_enabling_level_contend() {
    let wiring = "ref gnd: ground { j1.gnd, b1.oe, b2.oe }";
    let (code, message, _) = refusal(compile(&buffers(wiring, "")));
    assert_eq!(code, "C50301");
    for want in ["b1.y", "b2.y", "n"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn program_enables_that_both_rest_enabled_contend_in_firmware_absent() {
    let wiring = "ref gnd: ground { j1.gnd }\n  net oe_a: push_pull { pa.o, b1.oe }\n  net oe_b: push_pull { pb.o, b2.oe }";
    let (code, message, _) = refusal(compile(&buffers(
        wiring,
        "part pa: fx_out;\n  part pb: fx_out;",
    )));
    assert_eq!(code, "C50301");
    assert!(message.contains("firmware_absent"), "{message}");
}

#[test]
fn program_enables_that_rest_disjoint_are_unproved_program_select() {
    let wiring = "ref gnd: ground { j1.gnd }\n  net oe_a: push_pull { pa.o, b1.oe }\n  net oe_b: push_pull { pb.o, b2.oe }";
    let extra = "part pa: fx_out;\n  part pb: fx_out_hi;";
    let c = compile(&buffers(wiring, extra)).expect("the program owns the rest");
    assert_eq!(e3_unproved(&c), ["unproved: program_select(oe_a)"]);
}

#[test]
fn a_floating_program_enable_is_unproved_missing_fact_in_firmware_absent() {
    let wiring = "ref gnd: ground { j1.gnd }\n  net oe_a: push_pull { pa.o, b1.oe }\n  net oe_b: push_pull { pb.o, b2.oe }";
    let extra = "part pa: fx_tri;\n  part pb: fx_out;";
    let c = compile(&buffers(wiring, extra)).expect("a floating enable is unproved");
    assert!(
        e3_unproved(&c).contains(&"unproved: missing_fact oe_a.level(firmware_absent)"),
        "{:?}",
        c.erc
    );
}

#[test]
fn an_arbitrated_net_prints_the_join_name_in_place_of_the_unproved_row() {
    let wiring = "ref gnd: ground { j1.gnd }\n  net oe_a: push_pull { pa.o, b1.oe }\n  net oe_b: push_pull { pb.o, b2.oe }";
    let text = buffers(wiring, "part pa: fx_out;\n  part pb: fx_out_hi;").replace(
        "net n: push_pull",
        "net n: push_pull arbitrated_by quartzite:sensor_fw",
    );
    let c = compile(&text).expect("a stated arbiter accepts the net");
    assert!(e3_unproved(&c).is_empty(), "{:?}", c.erc);
    assert!(
        c.skipped.contains(&"join:E3_program_select".to_owned()),
        "{:?}",
        c.skipped
    );
}
