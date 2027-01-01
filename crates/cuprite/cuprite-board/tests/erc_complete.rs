//! The ERC carrier of `Compiled` (cuprite 7.5, decision N14-L507): `erc.complete` says whether the
//! subject sets of the rows were computed from the whole netlist. Fail closed: a port of a proto the front does not read or any unlisted skipped row makes it false.
//! A `module` instance no longer does: it is expanded first (7.3).

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};

const BOARD: &str = include_str!("data/led_board.cup");

fn packages() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "lib.st",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.st/facets.cupp"),
        ),
        (
            "lib.fx",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp"),
        ),
        (
            "lib.generic",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp"),
        ),
    ]
}

fn compile(text: &str) -> Result<Compiled, Failure> {
    let pk = packages();
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(name, text)| (*name, Source { path: name, text }))
        .collect();
    let board = Source {
        path: "board/sensor_board.cup",
        text,
    };
    compile_board(board, &facets)
}

#[test]
fn a_board_of_facet_parts_is_complete_and_states_nothing_yet() {
    let c = compile(BOARD).expect("compiles");
    assert!(c.erc.complete, "{:?}", c.skipped);
    assert!(c.erc.unproved.is_empty());
    assert!(c.erc.empty_subject.is_empty());
}

#[test]
fn syntax_only_rows_do_not_make_a_board_incomplete() {
    let with = BOARD.replacen(
        "    unused u2: analog;",
        "    require budget: v3v3.i_load <= 1mA over power_mode;\n    unused u2: analog;",
        1,
    );
    assert_ne!(with, BOARD, "the edit applies");
    let c = compile(&with).expect("compiles");
    assert!(c.skipped.iter().any(|s| s == "require"));
    assert!(c.erc.complete, "a require row adds no part, net or port");
}

#[test]
fn a_module_instance_is_expanded_and_the_board_is_complete() {
    // The report case holds the board; its expect_report.txt states the verdict.
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../conformance/cuprite/reports/erc_incomplete_netlist"
    );
    let board = std::fs::read_to_string(format!("{dir}/src/board.cup")).expect("board");
    let report = std::fs::read_to_string(format!("{dir}/expect_report.txt")).expect("report");
    assert!(report.contains("erc.complete = true"));
    let c = compile(&board).expect("compiles");
    assert!(!c.skipped.iter().any(|s| s == "module"), "{:?}", c.skipped);
    assert!(
        c.erc.complete,
        "the instances are expanded before the netlist"
    );
}
