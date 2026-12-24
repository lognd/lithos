//! A `const` integer outside the range of its declared integer type is refused with
//! `Q25102 const_not_fit_destination` (quartzite 3.1); the owner rule is fail closed, so the
//! value is never wrapped or truncated into the type. Boundary values: an unsigned and a signed
//! type, one inside and one outside at each edge.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, FactDb, File, FrontFailure, bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::{Registry, Symbol, render_text};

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

/// Blinky with `const n: <ty> = <value>;` appended: `None` when accepted, else the rendered
/// findings.
fn refused(ty: &str, value: &str) -> Option<Vec<String>> {
    let src = format!(
        "{}\nconst n: {ty} = {value};\n",
        String::from_utf8(read(BLINKY)).expect("utf-8")
    );
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    match check_program(&Symbol::new("blinky"), &files, &board, &facts) {
        Ok(_) => None,
        Err(FrontFailure::User(ds)) => {
            let reg = Registry::builtin();
            Some(
                ds.iter()
                    .map(|d| render_text(d, reg).expect("render"))
                    .collect(),
            )
        }
        Err(other) => panic!("{ty} = {value}: a defect, not a finding: {other:?}"),
    }
}

fn assert_ok(ty: &str, value: &str) {
    assert_eq!(refused(ty, value), None, "const n: {ty} = {value} fits");
}

fn assert_refused(ty: &str, value: &str) {
    let got = refused(ty, value).unwrap_or_else(|| panic!("const n: {ty} = {value} accepted"));
    assert_eq!(got.len(), 1, "{ty} = {value}: {got:?}");
    assert!(
        got[0].contains("Q25102") && got[0].contains("const_not_fit_destination"),
        "{ty} = {value}: {}",
        got[0]
    );
    assert!(
        got[0].contains(value.trim_start_matches('-')),
        "{ty} = {value}: the message names the value: {}",
        got[0]
    );
}

#[test]
fn u8_300_is_refused() {
    assert_refused("u8", "300");
}

#[test]
fn u8_boundary() {
    assert_ok("u8", "0");
    assert_ok("u8", "255");
    assert_refused("u8", "256");
}

#[test]
fn u8_negative_is_refused() {
    assert_refused("u8", "-1");
}

#[test]
fn i8_boundary() {
    assert_ok("i8", "-128");
    assert_ok("i8", "127");
    assert_refused("i8", "128");
    assert_refused("i8", "-129");
}

#[test]
fn wider_types_hold_it() {
    assert_ok("u16", "300");
    assert_ok("u16", "65535");
    assert_refused("u16", "65536");
    assert_ok("i32", "-2147483648");
    assert_refused("i32", "2147483648");
}
