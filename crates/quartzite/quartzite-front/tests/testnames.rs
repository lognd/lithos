//! The name checks of a member's `tests/` sources (quartzite 28.4, decision N14-L469):
//! every name a test file uses resolves against the board, the program, the file's probes and
//! worlds and the test's own bindings, or is refused with `R20201 name_unresolved` or
//! `Q18212 expect_inside_program` at its place. Run over the blinky program and its board.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, Checked, FactDb, File, bind_board, check_program, check_test_names, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::{Diagnostic, Registry, Symbol, render_text};

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";
const BLINKY_TEST: &str = "examples/blinky/blinky/tests/blink_toggles.qz";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The blinky program, its board and facts.
fn design() -> (FactDb, Board, Checked) {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("utf-8");
    let bytes: Vec<(&str, Vec<u8>)> = toml
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(|p| (p, read(p)))
        .collect();
    let files: Vec<File<'_>> = bytes
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&files).expect("facts");
    let carry = parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("board");
    let src = read(BLINKY);
    let program = [File {
        path: "blinky.qz",
        bytes: &src,
    }];
    let checked = check_program(&Symbol::new("blinky"), &program, &board, &facts).expect("checks");
    (facts, board, checked)
}

/// The findings on one test source.
fn findings(test: &str) -> Vec<Diagnostic> {
    let (facts, board, checked) = design();
    let files = [File {
        path: "tests/t.qz",
        bytes: test.as_bytes(),
    }];
    check_test_names(&files, &checked, &board, &facts)
}

/// The printed form of one finding.
fn text(d: &Diagnostic) -> String {
    render_text(d, Registry::builtin()).expect("a registered code")
}

/// `code line:col` of each finding.
fn places(ds: &[Diagnostic]) -> Vec<String> {
    ds.iter()
        .map(|d| {
            let t = text(d);
            let at = t
                .lines()
                .find_map(|l| l.trim().strip_prefix("--> "))
                .expect("a place");
            let mut tail = at.rsplitn(3, ':');
            let (col, line) = (tail.next().expect("col"), tail.next().expect("line"));
            format!("{} {line}:{col}", d.code())
        })
        .collect()
}

const HEAD: &str = "probe led_rises: board.led.rose();\n";

#[test]
fn the_shipped_test_of_blinky_resolves() {
    let src = String::from_utf8(read(BLINKY_TEST)).expect("utf-8");
    assert_eq!(places(&findings(&src)), Vec::<String>::new());
}

#[test]
fn an_unknown_name_in_a_test_is_refused_with_its_place() {
    let t = format!(
        "{HEAD}test t for blinky runs [sim] {{\n    drive board.no_such_net: 3.3V;\n    expect e: count(led_rises) in 0..=9;\n}}\n"
    );
    let ds = findings(&t);
    assert_eq!(places(&ds), ["R20201 3:11"]);
    assert!(
        text(&ds[0]).contains("board.no_such_net"),
        "{}",
        text(&ds[0])
    );
}

#[test]
fn a_board_port_net_or_peripheral_resolves_in_a_drive() {
    let t = format!(
        "{HEAD}test t for blinky runs [sim] {{\n    drive board.led: 3.3V;\n    expect e: count(led_rises) in 0..=9;\n}}\n"
    );
    assert_eq!(places(&findings(&t)), Vec::<String>::new());
}

#[test]
fn a_task_parameter_is_checked_and_a_misspelling_prints_the_nearest() {
    let ok = format!(
        "{HEAD}test t for blinky runs [sim] {{\n    drive blink.led: 3.3V;\n    expect e: count(led_rises) in 0..=9;\n}}\n"
    );
    assert_eq!(places(&findings(&ok)), Vec::<String>::new());
    let bad = ok.replace("blink.led", "blink.lde");
    let ds = findings(&bad);
    assert_eq!(places(&ds), ["R20201 3:11"]);
    assert!(text(&ds[0]).contains("`led`"), "nearest: {}", text(&ds[0]));
}

#[test]
fn a_world_the_files_do_not_declare_is_refused() {
    let t = format!(
        "{HEAD}world bench {{ }}\ntest t for blinky runs [sim] {{\n    world benchh;\n    expect e: count(led_rises) in 0..=9;\n}}\n"
    );
    assert_eq!(places(&findings(&t)), ["R20201 4:11"]);
    let ok = t.replace("benchh", "bench");
    assert_eq!(places(&findings(&ok)), Vec::<String>::new());
}

#[test]
fn an_expect_on_program_state_is_q18212_and_on_nothing_is_r20201() {
    let t = format!(
        "{HEAD}test t for blinky runs [sim] {{\n    expect a: cause == 0;\n    expect b: blink.on == 0;\n    expect c: nothing_here == 0;\n}}\n"
    );
    assert_eq!(
        places(&findings(&t)),
        ["Q18212 3:15", "Q18212 4:15", "R20201 5:15"]
    );
}

#[test]
fn a_probe_event_on_an_unknown_board_net_is_refused() {
    let t = "probe p: board.no_such_net.rose();\ntest t runs [sim] {\n    expect e: count(p) in 0..=1;\n}\n";
    assert_eq!(places(&findings(t)), ["R20201 1:10"]);
}

#[test]
fn test_locals_and_fault_edges_are_readable_in_an_expect() {
    let t = format!(
        "{HEAD}test t for blinky runs [sim] {{\n    let k = 2;\n    fault board.led: stuck_high at 1ms;\n    expect a: count(led_rises) in 0..=k;\n    expect b: count(led_rises) in 0..=1 after board.led.stuck_high.start;\n}}\n"
    );
    assert_eq!(places(&findings(&t)), Vec::<String>::new());
    let bad = t.replace("stuck_high.start", "stuck_low.start");
    assert_eq!(places(&findings(&bad)), ["Q18212 6:47"]);
}

/// The conformance cases of the name checks, each over the blinky design: the refusing source gives
/// the one finding the card names, at its place, with the name; the accepting source gives none.
#[test]
fn the_conformance_cases_of_the_name_checks_refuse_and_accept() {
    let cases = [
        "R20201_name_unresolved__test_unknown_net",
        "R20201_name_unresolved__test_unknown_task_param",
        "R20201_name_unresolved__test_unknown_world",
        "R20201_name_unresolved__test_expect_unknown_name",
        "Q18212_expect_inside_program__state_of_a_task",
    ];
    for case in cases {
        let dir = format!("conformance/quartzite/{case}");
        let toml = String::from_utf8(read(&format!("{dir}/expect.toml"))).expect("utf-8");
        let want = |key: &str| -> String {
            toml.lines()
                .find_map(|l| l.strip_prefix(key)?.trim().strip_prefix('='))
                .unwrap_or_else(|| panic!("{case}: no `{key}`"))
                .trim()
                .trim_matches(['"', '[', ']'])
                .to_owned()
        };
        let (code, at, name) = (want("code"), want("at"), want("message_contains"));
        let refuse = String::from_utf8(read(&format!("{dir}/refuse/src/main.qz"))).expect("utf-8");
        let ds = findings(&refuse);
        let lc = at.strip_prefix("src/main.qz:").expect("a place");
        assert_eq!(places(&ds), [format!("{code} {lc}")], "{case}");
        assert!(text(&ds[0]).contains(&name), "{case}: {}", text(&ds[0]));
        let accept = String::from_utf8(read(&format!("{dir}/accept/src/main.qz"))).expect("utf-8");
        assert_eq!(places(&findings(&accept)), Vec::<String>::new(), "{case}");
    }
}
