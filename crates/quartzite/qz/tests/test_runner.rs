//! `qz test` judges each test item and never reports green for one it did not execute (quartzite
//! 28, decision N14-L474). Run through the binary on a scratch copy of `examples/blinky`; nothing
//! under `examples/` is written.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use quartzite_corpus as corpus;

const TEST: &str = "blinky/tests/blink_toggles.qz";
const EXTRA: &str = "blinky/tests/other.qz";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
    for e in std::fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display())) {
        let e = e.expect("a directory entry");
        let dst = to.join(e.file_name());
        if e.file_type().expect("a file type").is_dir() {
            copy_dir(&e.path(), &dst);
        } else {
            std::fs::copy(e.path(), &dst).unwrap_or_else(|x| panic!("{}: {x}", dst.display()));
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir()
        .join(format!(
            "qz_runner_{name}_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ))
        .join("ws");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clear");
    }
    copy_dir(&corpus::repo_root().join("examples/blinky"), &dir);
    if dir.join(".lithos").exists() {
        std::fs::remove_dir_all(dir.join(".lithos")).expect("clear");
    }
    let to = dir.join("derived/cuprite/sensor_board@b.board_netlist.lart");
    std::fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
    let from = corpus::repo_root()
        .join("conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart");
    std::fs::copy(from, to).expect("the netlist fixture");
    dir
}

fn qz(ws: &Path, verb: &str) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg(verb)
        .current_dir(ws)
        .env_remove("QZ_TEST_INJECT")
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    (
        o.status.code().expect("an exit code"),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

const PROBE: &str =
    "use cuprite:sensor_board@b.board_netlist as board;\nprobe led_rises: board.led.rose();\n";

fn put_extra(ws: &Path, header: &str) {
    let text = format!(
        "{PROBE}\ntest other for blinky {header} {{\n    duration 1s;\n    expect e: count(led_rises) in 0..=9;\n}}\n"
    );
    std::fs::write(ws.join(EXTRA), text).expect("write");
}

fn qz_json(ws: &Path) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .args(["test", "--format", "json"])
        .current_dir(ws)
        .env_remove("QZ_TEST_INJECT")
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    (
        o.status.code().expect("an exit code"),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

// frob:tests crates/quartzite/qz/tests/test_runner.rs::a_test_that_cannot_run_is_named_counted_apart_and_exits_3
#[test]
fn a_test_that_cannot_run_is_named_counted_apart_and_exits_3() {
    let ws = scratch("unrun");
    let (code, all) = qz(&ws, "test");
    assert_eq!(code, 3, "{all}");
    assert!(
        all.contains("tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 1"),
        "{all}"
    );
    assert!(
        all.contains("blink_toggles.qz:4:1: `test blink_toggles`"),
        "{all}"
    );
    assert!(all.contains("not executed:"), "{all}");
    assert!(!all.contains("passed 1"), "{all}");
}

// frob:tests crates/quartzite/qz/tests/test_runner.rs::the_json_summary_carries_the_tally
#[test]
fn the_json_summary_carries_the_tally() {
    let ws = scratch("json");
    let (code, out) = qz_json(&ws);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("\"tests\":{"), "{out}");
    assert!(out.contains("\"not_executed\":1"), "{out}");
    assert!(out.contains("\"passed\":0"), "{out}");
}

// frob:tests crates/quartzite/qz/tests/test_runner.rs::an_unwaived_skip_is_t10101_and_a_waived_skip_is_counted_apart
#[test]
fn an_unwaived_skip_is_t10101_and_a_waived_skip_is_counted_apart() {
    let ws = scratch("skip");
    put_extra(&ws, "skip");
    let (code, all) = qz(&ws, "test");
    assert!(all.contains("T10101 skip_without_waiver"), "{all}");
    assert!(all.contains("other.qz"), "{all}");
    assert!(code >= 1, "{code} {all}");
    assert!(all.contains("passed 0"), "{all}");

    put_extra(
        &ws,
        "skip assumed(because: \"no rig\", expires: \"2027-06-01\")",
    );
    let (code, all) = qz(&ws, "test");
    assert!(!all.contains("T10101"), "{all}");
    assert!(all.contains("waived 1"), "{all}");
    assert!(all.contains("not executed 1"), "{all}");
    assert!(all.contains("passed 0"), "{all}");
    assert_eq!(code, 3, "{all}");
}

// frob:tests crates/quartzite/qz/tests/test_runner.rs::a_workspace_without_tests_runs_none
#[test]
fn a_workspace_without_tests_runs_none() {
    let ws = scratch("none");
    std::fs::remove_file(ws.join(TEST)).expect("rm");
    let (code, all) = qz(&ws, "test");
    assert!(
        all.contains("tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 0"),
        "{all}"
    );
    assert_eq!(code, 0, "{all}");
}
