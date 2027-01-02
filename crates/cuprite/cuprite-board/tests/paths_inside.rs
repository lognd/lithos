//! A path into an instance reaches the part of the flat board (cuprite 7.3 What a module may
//! hold, 7.3a `sequence_decl`, decision N14-L901): `power_mode`, `refdes`, the `at` of a bond
//! and `boot` take `<inst>.<part>`; an `assumed(net_unreachable, ..)` on an instance covers the
//! nets whose name begins with its path and a dot, and no other. A path to nothing is refused.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_carry::print;

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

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

/// A module `blk` with a load `q1` and a hole `mh`, and a board that places it as `l1` and
/// carries `body` after the instance.
fn board(body: &str) -> String {
    format!(
        "use lib.fx.fx_load;\nuse lib.fx.fx_mh;\nuse lib.fx.fx_avr;\nmodule blk() {{\n  part q1: fx_load;\n  part mh: fx_mh;\n  part m: fx_avr;\n  \
         unused {{ q1.vdd, q1.gnd, m.vcc, m.gnd, m.pb3, m.pa4, m.pa5, m.pa6 }}: nc;\n}}\n\
         board t rev a {{\n  boundary {{ temp_amb: -20degC..=60degC source \"fixture\" }}\n  \
         derating: none;\n  layout: none source \"fixture\";\n  {body}\n}}\n"
    )
}

fn first_code(out: Result<Compiled, Failure>) -> String {
    match out {
        Err(Failure::User(ds)) => ds[0].code().to_string(),
        Err(other) => panic!("a refusal with a code was expected: {other:?}"),
        Ok(_) => panic!("a refusal was expected"),
    }
}

fn carried(body: &str) -> String {
    let c = compile(&board(body)).unwrap_or_else(|e| panic!("{body}: {e:?}"));
    String::from_utf8(print(&c.carry)).expect("text")
}

#[test]
fn power_mode_takes_a_path() {
    let text = carried("power_mode run { l1.q1: run }\n  inst l1 = blk();");
    assert!(text.contains("l1.q1"), "{text}");
    let bad = board("power_mode run { l1.zz: run }\n  inst l1 = blk();");
    assert_eq!(first_code(compile(&bad)), "R20201");
}

#[test]
fn refdes_takes_a_path() {
    let text =
        carried("power_mode run;\n  inst l1 = blk();\n  refdes { parts: { l1.q1: \"U1\" } }");
    assert!(text.contains("l1.q1"), "{text}");
    let bad = board("power_mode run;\n  inst l1 = blk();\n  refdes { parts: { l1.zz: \"U1\" } }");
    assert_eq!(first_code(compile(&bad)), "C53120");
}

#[test]
fn bond_at_a_part_inside() {
    let body = "power_mode run;\n  inst l1 = blk();\n  ref chassis: chassis;\n  ref earth: chassis;\n  \
                bond earth -> chassis at l1.mh;";
    let text = carried(body);
    assert!(text.contains("l1.mh"), "{text}");
    let bad = body.replace("at l1.mh", "at l1.zz");
    assert_eq!(first_code(compile(&board(&bad))), "R20201");
}

#[test]
fn boot_of_a_part_inside() {
    let body = "power_mode run;\n  inst l1 = blk();\n  boot l1.m { mode: fixed -> .flash, debug: isp, reset: none }";
    let text = carried(body);
    assert!(text.contains("l1.m"), "{text}");
}

#[test]
fn axis_gang_takes_a_path() {
    let sw = "module sws() {\n  part j1: generic.switch { package: \"SW\" } source \"fixture\"\n  \
              unused { j1.p1, j1.p2 }: nc;\n}\n";
    let body = |gang: &str| {
        format!(
            "{sw}board t rev a {{\n  boundary {{ temp_amb: -20degC..=60degC source \"fixture\" }}\n  \
             derating: none;\n  layout: none source \"fixture\";\n  power_mode run;\n  \
             inst l1 = sws();\n  axis cells: [s13, s16] {{\n    {gang}: [closed, open]\n  }}\n}}\n"
        )
    };
    let c = compile(&body("l1.j1.pos")).unwrap_or_else(|e| panic!("{e:?}"));
    let text = String::from_utf8(print(&c.carry)).expect("text");
    assert!(text.contains("l1.j1"), "{text}");
    assert_eq!(first_code(compile(&body("l1.zz.pos"))), "C53118");
}
