//! A path into an instance in the host of a boot record and in the stages of a sense chain
//! (cuprite 7.3 Power modes and boot, 7.5; decisions N14-C112, N14-L901): `loaded_by: host(..)`
//! names the host part by its path, a stage of a `sense_chain` takes `<inst>.<part>`, and a path
//! to nothing is refused.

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

/// A module `blk` with a load `q1` and a processor `m`, and a board that places it as `l1` and
/// `l2` and carries `body` after the instances.
fn board(body: &str) -> String {
    format!(
        "use lib.fx.fx_load;\nuse lib.fx.fx_avr;\nmodule blk() {{\n  part q1: fx_load;\n  part m: fx_avr;\n  \
         unused {{ q1.vdd, q1.gnd, m.vcc, m.gnd, m.pb3, m.pa4, m.pa5, m.pa6 }}: nc;\n}}\n\
         board t rev a {{\n  boundary {{ temp_amb: -20degC..=60degC source \"fixture\" }}\n  \
         derating: none;\n  layout: none source \"fixture\";\n  power_mode run;\n  \
         inst l1 = blk();\n  inst l2 = blk();\n  {body}\n}}\n"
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

fn boot(loader: &str) -> String {
    format!("boot l2.m {{ mode: fixed -> .flash, debug: isp, reset: none, loaded_by: {loader} }}")
}

#[test]
fn loaded_by_names_a_host_inside() {
    let text = carried(&boot("host(l1.m)"));
    assert!(text.contains("loaded_by"), "{text}");
    assert!(text.contains("l1.m"), "{text}");
}

#[test]
fn loaded_by_over_a_bus_is_read() {
    let text = carried(&boot("host(l1.m, over: spi0)"));
    assert!(text.contains("l1.m"), "{text}");
}

#[test]
fn loaded_by_a_host_that_is_nothing_is_unresolved() {
    let bad = board(&boot("host(l1.zz)"));
    assert_eq!(first_code(compile(&bad)), "R20201");
}

#[test]
fn a_stage_takes_a_part_inside() {
    let text = carried("sense_chain i_a: Current { stage shunt = l1.q1; in_modes [run]; }");
    assert!(text.contains("l1.q1"), "{text}");
}

#[test]
fn a_stage_at_nothing_inside_is_unresolved() {
    let bad = board("sense_chain i_a: Current { stage shunt = l1.zz; in_modes [run]; }");
    assert_eq!(first_code(compile(&bad)), "R20201");
}

#[test]
fn an_axis_on_a_part_inside() {
    let text = carried("axis cells: [s13, s16] on l1.q1;");
    assert!(text.contains("l1.q1"), "{text}");
}

#[test]
fn an_axis_on_nothing_inside_is_unresolved() {
    let bad = board("axis cells: [s13, s16] on l1.zz;");
    assert_eq!(first_code(compile(&bad)), "R20201");
}

#[test]
fn a_stage_part_inside_is_among_the_parts_of_the_stage() {
    let text = carried("sense_chain i_a: Current { stage shunt = l1.q1; in_modes [run]; }");
    assert!(text.contains("parts: [l1"), "{text}");
}
