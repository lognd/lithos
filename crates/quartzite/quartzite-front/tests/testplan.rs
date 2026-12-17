//! The reader of the `test` items of a member's test sources (quartzite 28.3, decision N14-L474):
//! the header clauses and the statement heads of each test, nothing resolved and nothing run.

use quartzite_front::{File, SkipKind, TestRow, read_tests};

fn rows(text: &str) -> Vec<TestRow> {
    read_tests(&[File {
        path: "tests/t.qz",
        bytes: text.as_bytes(),
    }])
}

#[test]
fn each_test_item_is_read_with_its_header_and_body_heads() {
    let r = rows(
        "probe p: board.led.rose();\n\
         test a for blinky runs [sim] {\n    duration 1s;\n    drive board.x: 3.7Vdc;\n    expect e1: count(p) in 0..=0;\n    expect e2: count(p) in 0..=1;\n}\n\
         test b runs [sim, twin(model)] {\n    world w;\n    expect e: count(p) in 0..=0;\n}\n",
    );
    assert_eq!(r.len(), 2, "{r:?}");
    assert_eq!((r[0].name.as_str(), r[0].line, r[0].col), ("a", 2, 1));
    assert_eq!(r[0].levels, ["sim"]);
    assert_eq!(r[0].expects, 2);
    assert_eq!(r[0].uses, ["duration", "drive"]);
    assert_eq!(r[0].skip, SkipKind::No);
    assert!(!r[0].fixture);
    assert_eq!(r[1].name, "b");
    assert_eq!(r[1].levels, ["sim", "twin"]);
    assert_eq!(r[1].uses, ["world"]);
}

#[test]
fn a_test_without_runs_is_a_sim_test() {
    let r = rows("test a { expect e: count(p) in 0..=0; }\n");
    assert_eq!(r[0].levels, ["sim"]);
}

#[test]
fn skip_with_assumed_is_a_waiver_and_bare_skip_is_not() {
    let r = rows(
        "test a skip assumed(because: \"x\", expires: \"2027-01-01\") { }\ntest b skip { }\ntest c { }\n",
    );
    assert_eq!(r[0].skip, SkipKind::Waived);
    assert_eq!(r[1].skip, SkipKind::Unwaived);
    assert_eq!(r[2].skip, SkipKind::No);
}

#[test]
fn an_expects_fixture_and_nested_blocks_are_read() {
    let r = rows(
        "test a expects R20201 { }\ntest b { forall x in d { expect e: x in 0..=1; fault board.n: stuck; } }\n",
    );
    assert!(r[0].fixture);
    assert_eq!(r[1].expects, 1);
    assert_eq!(r[1].uses, ["forall", "fault"]);
}

#[test]
fn a_source_that_does_not_parse_yields_no_rows() {
    assert!(rows("test a {{{ \n").is_empty());
}
