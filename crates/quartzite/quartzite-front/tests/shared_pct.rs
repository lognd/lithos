//! The initial value of a `shared` object of a `pct` type (decision N14-L585, fail closed): a
//! constant exact at the scale of the field and inside its interval, or a coded refusal. The
//! written decimals of the literal count: `69%`, `69.0%` and `69.00%` fit `pct<u8>`, `69.000%`
//! does not even when its value is whole.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, FactDb, File, FrontFailure, bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn world() -> (FactDb, Board) {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("utf-8");
    let paths: Vec<String> = toml
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(str::to_owned)
        .collect();
    let bytes: Vec<(&str, Vec<u8>)> = paths.iter().map(|p| (p.as_str(), read(p))).collect();
    let files: Vec<File<'_>> = bytes
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&files).unwrap_or_else(|e| panic!("facts: {e:?}"));
    let carry = parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("board");
    (facts, board)
}

/// Blinky with `shared p: <ty> = <init>;` appended: the codes of the findings, empty when accepted.
fn outcome(ty: &str, init: &str) -> Vec<String> {
    let src = format!(
        "{}\nshared p: {ty} = {init};\n",
        String::from_utf8(read(BLINKY)).expect("utf-8")
    );
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    match check_program(&Symbol::new("blinky"), &files, &board, &facts) {
        Ok(_) => Vec::new(),
        Err(FrontFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        Err(other) => vec![format!("not a finding: {other:?}")],
    }
}

fn accepted(ty: &str, init: &str) {
    assert_eq!(outcome(ty, init), Vec::<String>::new(), "{ty} = {init}");
}

fn refused(ty: &str, init: &str, code: &str) {
    assert_eq!(outcome(ty, init), [code], "{ty} = {init}");
}

#[test]
fn shared_pct_u16_takes_up_to_two_written_percent_decimals() {
    for init in ["37%", "37.0%", "37.00%", "37.5%", "37.50%", "0%", "655.35%"] {
        accepted("pct<u16>", init);
    }
}

#[test]
fn shared_pct_u16_refuses_a_lost_digit_as_r25009() {
    for init in ["37.505%", "37.500%", "37.0000%", "0.001%"] {
        refused("pct<u16>", init, "R25009");
    }
}

#[test]
fn shared_pct_u16_refuses_a_value_past_the_width_as_r25001() {
    for init in ["655.36%", "700%", "-1%", "-0.5%"] {
        refused("pct<u16>", init, "R25001");
    }
}

#[test]
fn shared_pct_u8_takes_whole_percents_only() {
    for init in ["69%", "255%", "0%"] {
        accepted("pct<u8>", init);
    }
    // a written decimal is a claim of precision: refused even when the value is whole
    refused("pct<u8>", "69.0%", "R25009");
    refused("pct<u8>", "69.00%", "R25009");
    refused("pct<u8>", "69.5%", "R25009");
    refused("pct<u8>", "256%", "R25001");
}

#[test]
fn a_ranged_shared_pct_is_refused_outside_its_interval() {
    accepted("pct<u16, 10%..=90%>", "50%");
    accepted("pct<u16, 10%..=90%>", "10%");
    accepted("pct<u16, 10%..=90%>", "90%");
    refused("pct<u16, 10%..=90%>", "5%", "R25001");
    refused("pct<u16, 10%..=90%>", "90.01%", "R25001");
    refused("pct<u8, 10%..=90%>", "91%", "R25001");
    accepted("pct<u8, 10%..=90%>", "50%");
}

#[test]
fn a_bare_number_for_a_shared_pct_is_q25512() {
    for init in ["37", "0"] {
        refused("pct<u16>", init, "Q25512");
        refused("pct<u8>", init, "Q25512");
        refused("pct<u16, 10%..=90%>", init, "Q25512");
    }
    // a bare decimal is refused earlier, as a unit-less number
    for init in ["0.375", "37.5"] {
        assert_eq!(outcome("pct<u16>", init).len(), 1, "{init}");
    }
}

#[test]
fn another_unit_for_a_shared_pct_is_refused() {
    assert_eq!(outcome("pct<u16>", "5V").len(), 1);
}
