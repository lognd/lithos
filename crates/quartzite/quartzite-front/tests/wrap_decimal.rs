//! `.to(T, .wrap)` on a decimal scale is refused in the front (quartzite 8.1, N14-L584): a
//! conversion whose source or target is a `pct` type gives `Q25517 pct_form_not_built`, the message
//! names the conversion as written and the fix (`.sat` or a rounding word). A binary `.wrap` is
//! unchanged.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Expr, FactDb, File, FrontFailure, Items, RangeMode, Stmt, bind_board, check_program,
    compile_facts,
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

/// The whole program text (blinky with its task replaced) checked.
fn check_src(src: &str) -> Result<Items, FrontFailure> {
    let (facts, board) = world();
    let files = [File {
        path: "src/main.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

fn with_task(task: &str) -> Result<Items, FrontFailure> {
    let src = String::from_utf8(read(BLINKY)).expect("utf-8");
    assert!(src.contains(BLINK_TASK));
    check_src(&src.replace(BLINK_TASK, task))
}

/// A task with the states `x` and `y` and the one statement `stmt`.
fn conv(x: &str, y: &str, stmt: &str) -> Result<Items, FrontFailure> {
    with_task(&format!(
        "task blink(led: Pin[Output]) {{ static x: {x} = 0{}; static y: {y} = 0{}; \
         static on: bool = false; {stmt} led.set(on); }}",
        if x.starts_with("pct") { "%" } else { "" },
        if y.starts_with("pct") { "%" } else { "" },
    ))
}

/// The rendered findings of a refused program as (code, note).
fn refused(got: Result<Items, FrontFailure>) -> Vec<(String, String)> {
    match got {
        Err(FrontFailure::User(ds)) => ds
            .iter()
            .map(|d| {
                let json = regolith_diag::render_json(d, regolith_diag::Registry::builtin())
                    .expect("a registered code");
                (d.code().to_string(), json.to_string())
            })
            .collect(),
        other => panic!("want findings, got {other:?}"),
    }
}

fn want_q25517(got: Result<Items, FrontFailure>, call: &str) {
    let ds = refused(got);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(ds[0].0, "Q25517", "{ds:?}");
    assert!(ds[0].1.contains(call), "{call} not in {}", ds[0].1);
    assert!(ds[0].1.contains(".sat"), "the fix names .sat: {}", ds[0].1);
}

#[test]
fn wrap_pct16_to_pct8_refused() {
    want_q25517(
        conv("pct<u16>", "pct<u8>", "y = x.to(pct<u8>, .wrap);"),
        "x.to(pct<u8>, .wrap)",
    );
}

#[test]
fn wrap_pct16_to_u8_refused() {
    want_q25517(
        conv("pct<u16>", "u8", "y = x.to(u8, .wrap);"),
        "x.to(u8, .wrap)",
    );
}

#[test]
fn wrap_u8_to_pct16_refused() {
    want_q25517(
        conv("u8", "pct<u16>", "y = x.to(pct<u16>, .wrap);"),
        "x.to(pct<u16>, .wrap)",
    );
}

#[test]
fn wrap_with_a_rounding_word_on_decimal_is_still_refused() {
    want_q25517(
        conv("pct<u16>", "pct<u8>", "y = x.to(pct<u8>, .round, .wrap);"),
        ".wrap",
    );
}

#[test]
fn wrap_of_a_pct_literal_refused() {
    want_q25517(
        conv("u8", "pct<u8>", "y = 200%.to(pct<u8>, .wrap);"),
        ".wrap",
    );
}

#[test]
fn sat_or_a_rounding_word_is_accepted_on_decimal() {
    for (x, y, stmt) in [
        ("pct<u16>", "pct<u8>", "y = x.to(pct<u8>, .round, .sat);"),
        ("pct<u16>", "u8", "y = x.to(u8, .round, .sat);"),
        ("u8", "pct<u16>", "y = x.to(pct<u16>, .sat);"),
    ] {
        assert!(conv(x, y, stmt).is_ok(), "{stmt}");
    }
}

#[test]
fn wrap_binary_unchanged() {
    let items = conv("u8", "u8", "y = (x + x).to(u8, .wrap);").expect("a binary wrap builds");
    let Some(Stmt::Assign { value, .. }) = items.tasks[0].body.first() else {
        panic!("assign first")
    };
    let Expr::Conv { range, .. } = value else {
        panic!("conversion, got {value:?}")
    };
    assert_eq!(*range, Some(RangeMode::Wrap));
}

// ---------------------------------------------------------------- the conformance cases

const CASES: [(&str, &str); 3] = [
    (
        "Q25517_pct_form_not_built__wrap_on_decimal",
        "x.to(pct<u8>, .wrap)",
    ),
    (
        "Q25517_pct_form_not_built__wrap_pct16_to_u8",
        "x.to(u8, .wrap)",
    ),
    (
        "Q25517_pct_form_not_built__wrap_u8_to_pct16",
        "x.to(pct<u16>, .wrap)",
    ),
];

fn case_src(case: &str, side: &str) -> String {
    String::from_utf8(read(&format!(
        "conformance/quartzite/{case}/{side}/src/main.qz"
    )))
    .expect("utf-8")
}

#[test]
fn the_cases_refuse_and_accept_at_the_conversion() {
    for (case, call) in CASES {
        let ds = refused(check_src(&case_src(case, "refuse")));
        assert_eq!(ds.len(), 1, "{case}: {ds:?}");
        assert_eq!(ds[0].0, "Q25517", "{case}");
        assert!(ds[0].1.contains(call), "{case}: {}", ds[0].1);
        assert!(
            ds[0].1.contains("\"col\":9,") && ds[0].1.contains("\"line\":24"),
            "{case}: {}",
            ds[0].1
        );
        check_src(&case_src(case, "accept")).unwrap_or_else(|e| panic!("{case}: accept: {e:?}"));
    }
}

#[test]
fn the_cases_differ_from_the_blinky_task_only() {
    let base = String::from_utf8(read(BLINKY)).expect("utf-8");
    for (case, _) in CASES {
        for side in ["refuse", "accept"] {
            let src = case_src(case, side);
            for line in base.lines().filter(|l| !l.starts_with("task blink")) {
                assert!(src.contains(line), "{case} {side}: lost the line `{line}`");
            }
        }
    }
}
