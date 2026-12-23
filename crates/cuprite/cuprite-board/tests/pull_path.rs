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
    // `c.i` is left to `nc` unless the net uses it
    let nc = if net.contains("c.i") {
        ""
    } else {
        " unused { c.i }: nc;"
    };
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
  part c: fx_in;{nc}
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
    let in_pu = "part u: fx_mcu_pu;\n  part c2: fx_in;\n  unused { u.gnd, c2.i }: nc;";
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
    let parts = "port uart: Uart.dte on fx_hdr3.receptacle(3) { transient: none(because: \"bench supply, case fixture\"), pins { txd: 1, rxd: 2, gnd: 3 } }\n  unused { uart.rxd, uart.gnd }: nc;";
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

// Several pulls in parallel (decision N14-C176): legal while the first-order combined resistance
// stays inside the limits; the sink limit is computed, the rest is named unchecked.

/// `text` with the driver `d` swapped for the fixture that states `vol_max` and `iol`.
fn sink(text: &str) -> String {
    text.replace("part d: fx_od;", "part d: fx_od_sink;")
        .replace(
            "use lib.fx.fx_od;\n",
            "use lib.fx.fx_od;\nuse lib.fx.fx_od_sink;\n",
        )
}

fn res(name: &str, r: &str) -> String {
    format!("part {name}: generic.resistor {{ r: {r}, size: 0402 }}")
}

const R47: &str = "4.7kohm +/- 1% ~ norm(3sigma)";
const R1K: &str = "1kohm +/- 1% ~ norm(3sigma)";

fn two_pulls(ra: &str, rb: &str) -> String {
    let parts = format!("{}\n  {}", res("r1", ra), res("r2", rb));
    sink(&board(&parts, "r1.p1, r2.p1", "c.i, r1.p2, r2.p2"))
}

#[test]
fn two_pulls_pass_when_the_sink_limit_is_provable() {
    let out = compile(&two_pulls(R47, R47)).expect("1.3 mA is under the 3 mA iol");
    // no member states a bus rise-time limit: named; the port states a current allowance: checked
    assert!(out.skipped.iter().any(|s| s == "pull_rise_time"));
    assert!(out.skipped.iter().all(|s| s != "pull_supply_budget"));
    assert!(out.skipped.iter().all(|s| s != "pull_sink_limit"));
}

#[test]
fn two_pulls_too_strong_for_the_driver_are_refused() {
    let (code, message, at) = refusal(compile(&two_pulls(R1K, R1K)));
    assert_eq!(code, "C50302");
    assert_eq!(at, "19:7");
    for want in ["net `n`", "pull_sink_limit", "d.o", "iol", "r1", "r2"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn the_sink_limit_edge_is_exact() {
    // two 2.2k +/- 1% pulls: 2178 ohm lowest each, (3.4 - 0.4) V over 1089 ohm is 2.755 mA
    assert!(compile(&two_pulls("2.2kohm +/- 1%", "2.2kohm +/- 1%")).is_ok());
    // two 2k +/- 1% pulls: 1980 ohm each, 3 V over 990 ohm is 3.03 mA, over the 3 mA iol
    let (code, _, _) = refusal(compile(&two_pulls("2kohm +/- 1%", "2kohm +/- 1%")));
    assert_eq!(code, "C50302");
}

#[test]
fn one_pull_too_strong_for_the_driver_is_refused() {
    let parts = res("r1", "500ohm +/- 1%");
    let text = sink(&board(&parts, "r1.p1", "c.i, r1.p2"));
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert!(message.contains("pull_sink_limit"), "{message}");
}

#[test]
fn two_pulls_with_a_driver_that_states_no_iol_are_refused_by_name() {
    let parts = format!("{}\n  {}", res("r1", R47), res("r2", R47));
    let text = board(&parts, "r1.p1, r2.p1", "c.i, r1.p2, r2.p2");
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    for want in ["pull_sink_limit", "not computable", "d.o", "iol"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn two_pulls_with_a_one_sided_resistance_are_refused_by_name() {
    let (code, message, _) = refusal(compile(&two_pulls(R47, ">= 4.7kohm")));
    assert_eq!(code, "C50302");
    assert!(
        message.contains("not computable") && message.contains("r2"),
        "{message}"
    );
}

#[test]
fn two_pulls_one_of_them_internal_are_refused_by_name() {
    let parts = format!("{}\n  part u: fx_mcu_pu;", res("r1", R47));
    let text = sink(&board(
        &parts,
        "r1.p1, u.vdd",
        "c.i, r1.p2, u.pa0 as gpio.in_pu",
    ));
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert!(
        message.contains("not computable") && message.contains("u.pa0"),
        "{message}"
    );
}

#[test]
fn two_pulls_to_a_rail_no_port_feeds_are_refused_by_name() {
    let parts = format!(
        "{}\n  {}\n  part u: fx_mcu_pu;",
        res("r1", R47),
        res("r2", R47)
    );
    // r2 hangs on a rail fed by the regulator-less part pin, not by a port
    let text = sink(&board(&parts, "r1.p1", "c.i, r1.p2, r2.p2"))
        .replace("net n:", "rail v2 from u.vdd { r2.p1 }\n  net n:");
    let out = compile(&text);
    let (code, message, _) = refusal(out);
    assert_eq!(code, "C50302");
    assert!(message.contains("not computable"), "{message}");
}

#[test]
fn one_pull_with_no_iol_passes_and_names_the_sink_limit() {
    let text = board(RES, "r1.p1", "c.i, r1.p2");
    let out = compile(&text).expect("one pull passes");
    for want in ["pull_sink_limit", "pull_rise_time"] {
        assert!(out.skipped.iter().any(|s| s == want), "{want}");
    }
    // the port states `i`: the supply budget of the one pull is computed
    assert!(out.skipped.iter().all(|s| s != "pull_supply_budget"));
}

#[test]
fn a_driverless_check_names_each_unchecked_item_once() {
    let out = compile(&two_pulls(R47, R47)).expect("compiles");
    let n = out
        .skipped
        .iter()
        .filter(|s| *s == "pull_rise_time")
        .count();
    assert_eq!(n, 1);
}

#[test]
fn pull_path_message_is_the_cause_alone() {
    let text = board("", "", "c.i");
    let (_, message, _) = refusal(compile(&text));
    assert!(
        message.starts_with("Open-drain net `n` has no pull path"),
        "{message}"
    );
    assert!(!message.contains('<'), "unfilled placeholder: {message}");
}

// Rise time (decision N14-C179): the 30%-70% rise `0.8473 R C` of the weakest parallel pull
// against the `rise_time_max` of a bus controller on the net, `C` the high end of the declared
// `parasitic` plus the `c_pin` of every member.

const BUS_PARTS: &str = "part u2: fx_i2c_od;\n  part u3: fx_i2c_odt;";

/// One I2C net `sda1` with the pulls `rs`, its `parasitic` row (when `cap` is `Some`).
fn bus(rs: &[&str], cap: Option<&str>) -> String {
    let mut parts = String::from(BUS_PARTS);
    let mut rail = Vec::new();
    let mut far = Vec::new();
    for (i, r) in rs.iter().enumerate() {
        let n = i + 1;
        parts.push_str("\n  ");
        parts.push_str(&res(&format!("r{n}"), r));
        rail.push(format!("r{n}.p1"));
        far.push(format!("r{n}.p2"));
    }
    let text = board(&parts, &rail.join(", "), &far.join(", "))
        .replace(
            "use lib.fx.fx_od;\n",
            "use lib.fx.fx_i2c_od;\nuse lib.fx.fx_i2c_odt;\n",
        )
        .replace("part d: fx_od;\n  part c: fx_in; unused { c.i }: nc;\n", "")
        .replace(
            "net n: open_drain { d.o, ",
            "net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, ",
        );
    match cap {
        Some(c) => {
            let head = text.trim_end().strip_suffix('}').expect("closing brace");
            format!("{head}  parasitic sda1 {{ c: {c} ~ uniform source \"layout rule\" }}\n}}\n")
        }
        None => text,
    }
}

const C60: &str = "15pF..=40pF";
const R10K: &str = "10kohm +/- 1% ~ norm(3sigma)";
const R22: &str = "2.2kohm +/- 1% ~ norm(3sigma)";

#[test]
fn a_slow_pull_up_is_refused_with_the_exact_rise_time() {
    let (code, message, at) = refusal(compile(&bus(&[R10K], Some(C60))));
    assert_eq!(code, "C51002");
    assert_eq!(at, "18:7");
    // 0.8473 x 10.1 kohm x (40 + 10 + 10) pF = 513.4638 ns, over the 300 ns of mode fast
    for want in [
        "sda1",
        "rise time",
        "513.4638",
        "300",
        "pull-up",
        "i2c1",
        "fast",
    ] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_fast_enough_pull_up_passes_and_checks_the_rise_time() {
    let out = compile(&bus(&[R22], Some(C60))).expect("113 ns is inside 300 ns");
    assert!(out.skipped.iter().all(|s| s != "pull_rise_time"));
}

#[test]
fn the_rise_time_edge_is_exact() {
    // 5.8 kohm +/- 1%: 5858 ohm, 0.8473 x 5858 x 60 pF = 297.80 ns
    assert!(compile(&bus(&["5.8kohm +/- 1%"], Some(C60))).is_ok());
    // 5.9 kohm +/- 1%: 5959 ohm, 0.8473 x 5959 x 60 pF = 302.94 ns
    let (code, _, _) = refusal(compile(&bus(&["5.9kohm +/- 1%"], Some(C60))));
    assert_eq!(code, "C51002");
}

#[test]
fn parallel_pulls_are_read_at_their_weakest_combination() {
    // two 10 kohm pulls: 10.1 kohm each, 5.05 kohm together, 256.7 ns: inside 300 ns
    assert!(compile(&bus(&[R10K, R10K], Some(C60))).is_ok());
    // two 15 kohm pulls: 7.575 kohm together, 385.1 ns: over
    let (code, message, _) = refusal(compile(&bus(
        &["15kohm +/- 1%", "15kohm +/- 1%"],
        Some(C60),
    )));
    assert_eq!(code, "C51002");
    assert!(message.contains("385.0"), "{message}");
}

#[test]
fn a_bus_with_no_declared_capacitance_passes_one_pull_and_names_it() {
    let out = compile(&bus(&[R22], None)).expect("one pull passes");
    assert!(out.skipped.iter().any(|s| s == "pull_rise_time"));
}

#[test]
fn two_pulls_with_no_declared_capacitance_are_refused_by_name() {
    let (code, message, _) = refusal(compile(&bus(&[R22, R22], None)));
    assert_eq!(code, "C50302");
    for want in ["pull_rise_time", "not computable", "parasitic"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn two_pulls_with_a_member_that_states_no_pin_capacitance_are_refused_by_name() {
    let text = bus(&[R22, R22], Some(C60))
        .replace(
            "part u3: fx_i2c_odt;",
            "part u3: fx_i2c_odt;\n  part c: fx_in;",
        )
        .replace("u3.sda,", "u3.sda, c.i,");
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert!(
        message.contains("pull_rise_time") && message.contains("c.i") && message.contains("c_pin"),
        "{message}"
    );
}

// Supply budget (decision N14-C179): the pulls draw at most `v_oc.hi / r.lo` each into a driver
// that holds the net at 0 V; the sum per rail must not exceed the allowance `i` of the weakest
// port that feeds the rail.

fn budget(limit: &str, rs: &[&str]) -> String {
    let parts: Vec<String> = rs
        .iter()
        .enumerate()
        .map(|(i, r)| res(&format!("r{}", i + 1), r))
        .collect();
    let rail: Vec<String> = (1..=rs.len()).map(|n| format!("r{n}.p1")).collect();
    let far: Vec<String> = (1..=rs.len()).map(|n| format!("r{n}.p2")).collect();
    let text = sink(&board(
        &parts.join("\n  "),
        &rail.join(", "),
        &format!("c.i, {}", far.join(", ")),
    ));
    text.replace("i: 0mA..=200mA", limit)
}

const R34: &str = "3.4kohm +/- 0%";

#[test]
fn the_supply_budget_edge_is_exact() {
    // each pull draws 3.4 V / 3.4 kohm = 1 mA; two draw exactly 2 mA
    assert!(compile(&budget("i: 0mA..=2mA", &[R34, R34])).is_ok());
    let (code, message, _) = refusal(compile(&budget("i: 0mA..=1.9mA", &[R34, R34])));
    assert_eq!(code, "C50302");
    for want in ["pull_supply_budget", "2 mA", "1.9 mA", "v3v3"] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn one_pull_over_the_supply_allowance_is_refused() {
    let (code, message, _) = refusal(compile(&budget("i: 0mA..=0.5mA", &[R34])));
    assert_eq!(code, "C50302");
    assert!(message.contains("pull_supply_budget"), "{message}");
}

#[test]
fn a_port_with_no_allowance_passes_one_pull_and_names_it() {
    let one = compile(&budget(", i: 0mA..=0mA", &[R34]).replace(", , i: 0mA..=0mA", ""));
    let out = one.expect("one pull passes");
    assert!(out.skipped.iter().any(|s| s == "pull_supply_budget"));
}

#[test]
fn a_port_with_no_allowance_refuses_two_pulls_by_name() {
    let two = budget("i: 0mA..=200mA", &[R34, R34]).replace(", i: 0mA..=200mA", "");
    let (code, message, _) = refusal(compile(&two));
    assert_eq!(code, "C50302");
    for want in ["pull_supply_budget", "not computable", "j1"] {
        assert!(message.contains(want), "{message}");
    }
}

// A mated member (decisions N14-L561, N14-L795, N14-L799) names `pull_path`. The unread-part cause
// has no board that reaches it today (an unknown part is the loader error), so it is unit-tested
// in src/pull_path.rs.

const HDR: &str = "part h: fx_hdr3;\n  unused { h.2, h.3 }: nc;";

/// The E3 `unproved` facts of a compiled board.
fn e3(out: &Compiled) -> Vec<String> {
    out.erc
        .unproved
        .iter()
        .filter(|(row, _)| row == "E3")
        .map(|(_, why)| why.clone())
        .collect()
}

#[test]
fn connector_member_names_pull_path_far_side_pull() {
    let out = compile(&board(HDR, "", "c.i, h.1")).expect("a connector may be pulled when mated");
    assert!(out.skipped.iter().any(|s| s == "pull_path"));
    assert!(out.skipped.iter().all(|s| s != "pull_part_unread"));
    assert_eq!(e3(&out), ["unproved: n.far_side_pull"]);
}

#[test]
fn port_member_names_pull_path_far_side_pull() {
    let parts = "port uart: Uart.dte on fx_hdr3.receptacle(3) { transient: none(because: \"bench supply, case fixture\"), pins { txd: 1, rxd: 2, gnd: 3 } }\n  unused { uart.rxd, uart.gnd }: nc;";
    let out = compile(&board(parts, "", "uart.txd")).expect("a port may be pulled when mated");
    assert!(out.skipped.iter().any(|s| s == "pull_path"));
    assert_eq!(e3(&out), ["unproved: n.far_side_pull"]);
}

#[test]
fn a_mated_net_does_not_make_the_netlist_incomplete() {
    let out = compile(&board(HDR, "", "c.i, h.1")).expect("compiles");
    assert!(out.erc.complete, "{:?}", out.skipped);
}

#[test]
fn zero_local_pulls_with_mated_member_is_unproved_not_refused() {
    let out = compile(&board(HDR, "", "c.i, h.1")).expect("no C50302 with a far-side member");
    assert_eq!(e3(&out).len(), 1);
}

#[test]
fn zero_local_pulls_no_far_side_is_refused() {
    let (code, message, _) = refusal(compile(&board("", "", "c.i")));
    assert_eq!(code, "C50302");
    assert!(message.contains("no pull path"), "{message}");
}

#[test]
fn a_net_with_a_pull_and_no_far_side_states_no_e3_unproved() {
    let out = compile(&board(RES, "r1.p1", "c.i, r1.p2")).expect("compiles");
    assert!(e3(&out).is_empty());
}

#[test]
fn mated_pull_over_rise_limit_still_refuses() {
    let text = bus(&[R10K], Some(C60))
        .replace(
            "part u2:",
            "part h: fx_hdr3;\n  unused { h.2, h.3 }: nc;\n  part u2:",
        )
        .replace("u3.sda, ", "u3.sda, h.1, ");
    let (code, _, _) = refusal(compile(&text));
    assert_eq!(code, "C51002");
}

// E3fix (decisions N14-L795, N14-L799 items 3 and 6): a resistor is a pull only when its far
// end is on a rail; a net a `bus` derives is read like a hand-written one.

/// A resistor `r1` on `n` whose far pin `r1.p1` is on `far`: a ground `ref` member.
fn far_at_ground() -> String {
    board(RES, "", "c.i, r1.p2").replace(
        "ref gnd: ground { j1.gnd }",
        "ref gnd: ground { j1.gnd, r1.p1 }",
    )
}

#[test]
fn a_resistor_to_ground_is_no_pull() {
    let (code, message, _) = refusal(compile(&far_at_ground()));
    assert_eq!(code, "C50302");
    assert!(message.contains("no pull path"), "{message}");
}

#[test]
fn a_resistor_to_a_signal_net_is_no_pull() {
    let parts = format!("{RES}\n  part c2: fx_in;");
    let text = board(&parts, "", "c.i, r1.p2")
        .replace("net n:", "net m: push_pull { r1.p1, c2.i }\n  net n:");
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert!(message.contains("net `n`"), "{message}");
}

#[test]
fn a_resistor_to_a_rail_stays_a_pull_when_the_far_pin_is_listed_second() {
    let text = board(RES, "r1.p2", "c.i, r1.p1");
    assert!(
        compile(&text).is_ok(),
        "the far pin of r1.p1 is r1.p2, on the rail"
    );
}

/// A bus board whose derived nets have no pull.
const BARE_BUS: &str = "use lib.fx.fx_i2c_ctl;\nuse lib.fx.fx_i2c_tgt;\nboard t rev a {\n  boundary { temp_amb: -20degC..=60degC source \"case fixture\" }\n  derating: none;\n  layout: none source \"case fixture\";\n  power_mode run;\n  part m: fx_i2c_ctl;\n  part s: fx_i2c_tgt;\n  bus i2c_main: I2c {\n    controller: m.i2c1(..),\n    target: s.i2c(..)\n  };\n}\n";

#[test]
fn a_bus_derived_open_drain_net_with_no_pull_is_refused() {
    let (code, message, _) = refusal(compile(BARE_BUS));
    assert_eq!(code, "C50302");
    assert!(message.contains("i2c_main.sda"), "{message}");
}

// E3dir (decisions N14-L911, N14-L923): the rest level of an open-drain net is the level its
// drivers cannot make. Low-pulling drivers rest high, `open_source` drivers rest low.

/// `text` with the driver `d` swapped for the `open_source` fixture.
fn os(text: &str) -> String {
    text.replace("part d: fx_od;", "part d: fx_os;").replace(
        "use lib.fx.fx_od;\n",
        "use lib.fx.fx_od;\nuse lib.fx.fx_os;\nuse lib.fx.fx_pd_in;\n",
    )
}

const UNIT_PD: &str = "part u: fx_mcu_pu;\n  part c2: fx_in;\n  unused { u.gnd, c2.i }: nc;";

#[test]
fn an_open_source_driver_rests_low_and_a_resistor_to_ground_is_its_pull() {
    let out =
        compile(&os(&far_at_ground())).expect("a pull to ground is the pull of an open_source net");
    assert!(out.skipped.iter().all(|s| s != "pull_path"));
    assert!(e3(&out).is_empty(), "{:?}", e3(&out));
}

#[test]
fn an_open_source_driver_refuses_a_resistor_to_a_rail() {
    let text = os(&board(RES, "r1.p1", "c.i, r1.p2"));
    let (code, message, at) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert_eq!(at, "19:7");
    for want in [
        "r1",
        "v3v3",
        "rests low",
        "Add one resistor from the net to a ground",
    ] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn an_open_drain_driver_names_the_rest_level_and_the_rail_to_add() {
    let (code, message, _) = refusal(compile(&far_at_ground()));
    assert_eq!(code, "C50302");
    for want in [
        "r1",
        "gnd",
        "rests high",
        "Add one resistor from the net to a rail",
    ] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn a_pull_down_suffix_is_no_pull_for_an_open_drain_driver() {
    let text = board(UNIT_PD, "u.vdd", "u.pa0 as gpio.in pull(down)");
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert!(message.contains("u.pa0"), "{message}");
}

#[test]
fn a_pull_down_suffix_is_a_pull_for_an_open_source_driver_in_the_case_axis() {
    let text = os(&board(UNIT_PD, "u.vdd", "u.pa0 as gpio.in pull(down)"));
    let out = compile(&text).expect("an internal pull down is the pull of an open_source net");
    assert_eq!(e3(&out), ["unproved: pull_case_axis"]);
}

#[test]
fn a_reset_pull_down_alone_is_no_pull_for_an_open_drain_driver() {
    let text = board("part p: fx_pd_in;", "", "p.i").replace(
        "use lib.fx.fx_od;\n",
        "use lib.fx.fx_od;\nuse lib.fx.fx_pd_in;\n",
    );
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50302");
    assert!(message.contains("p.i"), "{message}");
}

#[test]
fn a_reset_pull_down_is_the_pull_of_an_open_source_net_in_the_case_axis() {
    let text = os(&board("part p: fx_pd_in;", "", "p.i"));
    let out = compile(&text).expect("a reset pull down pulls an open_source net");
    assert_eq!(e3(&out), ["unproved: pull_case_axis"]);
}

#[test]
fn an_internal_pull_up_alone_is_proved_only_in_the_case_axis() {
    let in_pu = "part u: fx_mcu_pu;\n  part c2: fx_in;\n  unused { u.gnd, c2.i }: nc;";
    let out = compile(&board(in_pu, "u.vdd", "u.pa0 as gpio.in_pu")).expect("compiles");
    assert_eq!(e3(&out), ["unproved: pull_case_axis"]);
}

#[test]
fn a_resistor_pull_to_a_rail_states_no_case_axis_fact() {
    let out = compile(&board(RES, "r1.p1", "c.i, r1.p2")).expect("compiles");
    assert!(e3(&out).is_empty());
}

#[test]
fn opposite_open_drivers_on_one_net_are_contention() {
    let text = board("part e: fx_os;", "", "e.o, c.i").replace(
        "use lib.fx.fx_od;\n",
        "use lib.fx.fx_od;\nuse lib.fx.fx_os;\n",
    );
    let (code, message, _) = refusal(compile(&text));
    assert_eq!(code, "C50301");
    assert!(
        message.contains("e.o") && message.contains("d.o"),
        "{message}"
    );
}

#[test]
fn an_output_with_no_stated_drive_is_a_missing_fact_not_a_guess() {
    let parts = format!("{RES}\n  part u: fx_mcu_pu;\n  unused {{ u.gnd }}: nc;");
    let text = board(&parts, "r1.p1, u.vdd", "c.i, r1.p2, u.pa0 as gpio.out");
    let out = compile(&text).expect("a missing fact is unproved, not refused");
    assert_eq!(e3(&out), ["unproved: missing_fact u.pa0.drive"]);
}

#[test]
fn a_resistor_to_a_far_side_net_prints_the_port_and_rail_lines() {
    let parts = format!(
        "{RES}\n  port uart: Uart.dte on fx_hdr3.receptacle(3) {{ transient: none(because: \"bench supply, case fixture\"), pins {{ txd: 1, rxd: 2, gnd: 3 }} }}\n  unused {{ uart.txd, uart.gnd }}: nc;\n  net m: push_pull {{ r1.p1, uart.rxd }}"
    );
    let (code, message, _) = refusal(compile(&board(&parts, "", "c.i, r1.p2")));
    assert_eq!(code, "C50302");
    for want in [
        "port <NAME>: <Proto> on ",
        "{ .. }`",
        "rail m from <NAME>.<ROLE> { .. }",
        "carries a supply",
    ] {
        assert!(message.contains(want), "{message}");
    }
}

#[test]
fn the_open_source_word_is_one_constant_in_the_drive_list() {
    assert_eq!(cuprite_front::OPEN_SOURCE, "open_source");
    assert_eq!(
        cuprite_front::DRIVE_WORDS,
        [
            "push_pull",
            "open_drain",
            "open_source",
            "tri_state",
            "source"
        ]
    );
}
