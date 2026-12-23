//! The `fpga_if` join names of `compile_board` (cuprite 7.5 E1, E2, E3, E11; decisions N14-L900,
//! N14-L916): direction is carried only, so a board with an `fpga_if` member names the joins
//! `lithos check` reads and states no direction itself.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};

fn compile(net: &str, extra_part: &str, ground: &str) -> Result<Compiled, Failure> {
    let text = format!(
        "use galena:top.interface as fpga_if;
use lib.fx.fx_fpga as fx_fpga;
use lib.fx.fx_in18 as fx_in18;
use lib.fx.fx_dnc as fx_dnc;
board t rev a {{
  boundary {{ temp_amb: -20degC..=60degC source \"case fixture\" }}
  derating: none;
  layout: none source \"case fixture\";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in18;
  {extra_part}
  port j1: Power.dc.in {{ v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=500mA, transient: none(because: \"bench supply\") }}
  ref gnd: ground {{ j1.gnd, fpga.gnd{ground} }}
  rail v1v8 from j1.vin {{ fpga.vccio0_a, fpga.vccio0_b }}
  testpoint tp_1v8: Probe {{ net: v1v8, class: .pogo, side: .bottom }}
  testpoint tp_gnd: Probe {{ net: gnd, class: .pogo, side: .bottom }}
  {net}
  unused {{ fpga.b0_2 }}: nc;
}}
"
    );
    let fx = Source {
        path: "lib.fx",
        text: include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp"),
    };
    let board = Source {
        path: "board/t.cup",
        text: &text,
    };
    compile_board(board, &[("lib.fx", fx)])
}

fn has(c: &Compiled, name: &str) -> bool {
    c.skipped.iter().any(|s| s == name)
}

const ALONE: &str = "net led: push_pull { fpga_if.led, fpga.b0_1, a.i }";

#[test]
fn a_port_alone_with_an_input_names_e1_e2_e11_and_not_e3() {
    let c = compile(ALONE, "", "").expect("compiles");
    assert!(has(&c, "join:E1_fpga_port_set"), "{:?}", c.skipped);
    assert!(has(&c, "join:E11_io_standard"));
    assert!(has(&c, "join:E2_fpga_port_direction"));
    assert!(!has(&c, "join:E3_fpga_port_direction"));
}

#[test]
fn a_port_on_a_ground_names_e3() {
    let c = compile(
        "net led: push_pull { fpga.b0_1, a.i }",
        "",
        ", fpga_if.led0",
    )
    .expect("compiles");
    assert!(has(&c, "join:E3_fpga_port_direction"), "{:?}", c.skipped);
    assert!(!has(&c, "join:E2_fpga_port_direction"));
}

#[test]
fn two_ports_on_one_net_name_e3_and_not_e2() {
    let c = compile(
        "net led: push_pull { fpga_if.led, fpga_if.led2, fpga.b0_1, a.i }",
        "",
        "",
    )
    .expect("compiles");
    assert!(has(&c, "join:E3_fpga_port_direction"), "{:?}", c.skipped);
    assert!(!has(&c, "join:E2_fpga_port_direction"));
}

#[test]
fn the_join_names_each_appear_once() {
    let c = compile(
        "net led: push_pull { fpga_if.led, fpga.b0_1, a.i }\n  net led2: push_pull { fpga_if.led2, a2.i }",
        "part a2: fx_in18;",
        "",
    )
    .expect("compiles");
    let n = c
        .skipped
        .iter()
        .filter(|s| *s == "join:E2_fpga_port_direction")
        .count();
    assert_eq!(n, 1, "{:?}", c.skipped);
}

#[test]
fn join_names_do_not_make_the_netlist_incomplete() {
    let c = compile(ALONE, "", "").expect("compiles");
    assert!(c.erc.complete, "{:?}", c.skipped);
}

#[test]
fn a_board_without_an_fpga_member_names_no_join() {
    let c = compile("net led: push_pull { fpga.b0_1, a.i }", "", "").expect("compiles");
    assert!(!c.skipped.iter().any(|s| s.starts_with("join:E1_")));
    assert!(!has(&c, "join:E11_io_standard"));
}

#[test]
fn a_push_pull_driver_on_the_net_names_e3_and_not_e2() {
    let c = compile(
        "net led: push_pull { fpga_if.led, d.o, fpga.b0_1, a.i }",
        "part d: fx_dnc;\n  unused { d.dnc1 }: nc;",
        "",
    )
    .expect("compiles");
    assert!(has(&c, "join:E3_fpga_port_direction"), "{:?}", c.skipped);
    assert!(!has(&c, "join:E2_fpga_port_direction"));
}
