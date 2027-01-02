//! The old fixed-point spellings (`sq<m, n>`, `uq<m, n>`, an unlabeled `fixed<i16, 2>`) are refused
//! by `R25224 fixed_point_spelling` with a message that says what each reading is and asks which is
//! meant (decision N14-M240). It offers no edit. A width past 64 is `R25223 int_width_invalid`
//! alone; a fraction past the width stays `R10201 syntax_unexpected`. Range forms of `sq`/`uq`
//! (three arguments) are not this refusal.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, FactDb, File, FrontFailure, bind_board, check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";
const BLINK_TASK: &str =
    "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }";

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

fn line_col(src: &str, at: usize) -> (usize, usize) {
    let head = &src[..at];
    let line = head.matches('\n').count() + 1;
    let col = head.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, col)
}

/// The findings (as debug text) of blinky with `extra` after its task, and the place of `mark`
/// (the first byte of `mark` in the source) as (line, col).
fn findings(extra: &str, mark: &str) -> (Vec<String>, (usize, usize)) {
    let src = String::from_utf8(read(BLINKY))
        .expect("utf-8")
        .replace(BLINK_TASK, &format!("{BLINK_TASK}\n{extra}"));
    let at = src
        .find(mark)
        .unwrap_or_else(|| panic!("no {mark} in the source"));
    let place = line_col(&src, at);
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    match check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items) {
        Err(FrontFailure::User(ds)) => (ds.iter().map(|d| format!("{d:?}")).collect(), place),
        Ok(_) => (Vec::new(), place),
        other => panic!("{extra}: {other:?}"),
    }
}

/// The findings of `fn f(x: <ty>) -> bool { return true; }` and the place of `ty`.
fn param(ty: &str) -> (Vec<String>, (usize, usize)) {
    findings(
        &format!("fn f(x: {ty}) -> bool {{ return true; }}"),
        &format!("{ty}) -> bool"),
    )
}

fn is_code(d: &str, letter: &str, stage: u8, family: u8, seq: u8) -> bool {
    d.contains(&format!(
        "letter: {letter}, stage: {stage}, family: {family}, seq: {seq}"
    ))
}

fn at(d: &str, (line, col): (usize, usize)) -> bool {
    d.contains(&format!("line: {line}")) && d.contains(&format!("col: {col}"))
}

const R25224: (&str, u8, u8, u8) = ("R", 2, 52, 24);

fn is_r25224(d: &str) -> bool {
    is_code(d, R25224.0, R25224.1, R25224.2, R25224.3)
}

#[test]
fn sq_3_12_is_r25224_with_both_readings() {
    let (f, place) = param("sq<3, 12>");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(is_r25224(&f[0]), "{f:?}");
    assert!(at(&f[0], place), "want {place:?} in {f:?}");
    assert!(f[0].contains("fixed<i15, frac: 12>"), "{f:?}");
    assert!(f[0].contains("fixed<i16, frac: 12>"), "{f:?}");
    assert!(f[0].contains("which one is meant?"), "{f:?}");
}

#[test]
fn uq_0_16_prints_one_reading() {
    let (f, place) = param("uq<0, 16>");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(is_r25224(&f[0]), "{f:?}");
    assert!(at(&f[0], place), "want {place:?} in {f:?}");
    assert!(f[0].contains("fixed<u16, frac: 16>"), "{f:?}");
    assert!(!f[0].contains("fixed<i"), "{f:?}");
}

#[test]
fn unlabeled_fixed_i16_2_asks_binary_or_decimal() {
    let (f, place) = param("fixed<i16, 2>");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(is_r25224(&f[0]), "{f:?}");
    assert!(at(&f[0], place), "want {place:?} in {f:?}");
    assert!(f[0].contains("binary or decimal"), "{f:?}");
    assert!(f[0].contains("frac: 2"), "{f:?}");
    assert!(f[0].contains("dec: 2"), "{f:?}");
}

#[test]
fn a_dimension_wears_both_readings() {
    let (f, _) = param("A<sq<3, 12>>");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(is_r25224(&f[0]), "{f:?}");
    assert!(f[0].contains("A<fixed<i15, frac: 12>>"), "{f:?}");
    assert!(f[0].contains("A<fixed<i16, frac: 12>>"), "{f:?}");
}

#[test]
fn the_message_offers_no_edit() {
    let (f, _) = param("sq<3, 12>");
    for word in ["replace", "change it to", "did you mean", "fix:", "write "] {
        assert!(!f[0].contains(word), "{word}: {f:?}");
    }
}

#[test]
fn sq_range_form_is_not_r25224() {
    // three arguments: a range, not the old Q spelling. The toolchain may not build the form, but the
    // refusal is not this one.
    let src = String::from_utf8(read(BLINKY))
        .expect("utf-8")
        .replace(
            BLINK_TASK,
            &format!("{BLINK_TASK}\nfn g(x: int<0..=1>) -> uq<1, 15, 0..=1> {{ x.to(uq<1, 15, 0..=1>, .round, .sat) }}"),
        );
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    if let Err(FrontFailure::User(ds)) =
        check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
    {
        let f: Vec<String> = ds.iter().map(|d| format!("{d:?}")).collect();
        assert!(f.iter().all(|d| !is_r25224(d)), "{f:?}");
    }
}

#[test]
fn a_spelling_in_a_comment_or_a_string_raises_nothing() {
    let (f, _) = findings(
        "// sq<3, 12> is the old spelling\nfn g() -> bool { return true; }",
        "fn g()",
    );
    assert!(f.iter().all(|d| !is_r25224(d)), "{f:?}");
}

#[test]
fn fixed_i70_is_r25223_alone() {
    let (f, place) = param("fixed<i70, frac: 30>");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(is_code(&f[0], "R", 2, 52, 23), "{f:?}");
    assert!(at(&f[0], place), "want {place:?} in {f:?}");
}

#[test]
fn a_task_static_spelling_is_r25224() {
    let task = "task blink(led: Pin[Output]) { static s: sq<3, 12> = 0; static on: bool = false; led.set(on); }";
    let src = String::from_utf8(read(BLINKY))
        .expect("utf-8")
        .replace(BLINK_TASK, task);
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    match check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items) {
        Err(FrontFailure::User(ds)) => {
            let f: Vec<String> = ds.iter().map(|d| format!("{d:?}")).collect();
            assert_eq!(f.len(), 1, "{f:?}");
            assert!(is_r25224(&f[0]), "{f:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn fixed_i64_frac_30_is_accepted() {
    let (f, _) = param("fixed<i64, frac: 30>");
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn fixed_u16_frac_16_is_accepted() {
    let (f, _) = param("fixed<u16, frac: 16>");
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn fixed_i16_frac_2_is_accepted() {
    let (f, _) = param("fixed<i16, frac: 2>");
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn fixed_i16_frac_16_is_r10201() {
    let (f, place) = param("fixed<i16, frac: 16>");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(is_code(&f[0], "R", 1, 2, 1), "{f:?}");
    assert!(at(&f[0], place), "want {place:?} in {f:?}");
}

#[test]
fn r25224_is_registered() {
    let reg = regolith_diag::Registry::builtin();
    assert!(
        reg.explain("R25224 fixed_point_spelling").is_some()
            || reg.explain("fixed_point_spelling").is_some(),
        "R25224 is not in the registry"
    );
}
