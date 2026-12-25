//! Inputs `qz` must refuse, one test per finding of a trial of the binary, each run on a scratch
//! copy of `examples/blinky`. Nothing under `examples/` is written.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use quartzite_corpus as corpus;

const SRC: &str = "blinky/blinky.qz";
const TESTS: &str = "blinky/tests/blink_toggles.qz";

/// Remove a tree; an absent one is fine, any other failure would taint the test.
fn remove_tree(path: &Path) {
    let removed = std::fs::remove_dir_all(path);
    let absent = matches!(&removed, Err(e) if e.kind() == std::io::ErrorKind::NotFound);
    assert!(
        removed.is_ok() || absent,
        "remove {}: {removed:?}",
        path.display()
    );
}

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

/// Stands in for `cup check`: the netlist the corpus authored, at the carry path.
fn put_netlist(ws: &Path) {
    remove_tree(&ws.join(".lithos"));
    let to = ws.join("derived/cuprite/sensor_board@b.board_netlist.lart");
    std::fs::create_dir_all(to.parent().expect("a parent")).expect("mkdir");
    let from = corpus::repo_root()
        .join("conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart");
    std::fs::copy(from, to).expect("the netlist fixture");
}

/// A fresh copy of `examples/blinky`, unique to this test and run.
fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir()
        .join(format!(
            "qz_pilot_{name}_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ))
        .join("ws");
    remove_tree(&dir);
    copy_dir(&corpus::repo_root().join("examples/blinky"), &dir);
    put_netlist(&dir);
    dir
}

/// Replace `from`, which the file must hold, with `to`.
fn edit(ws: &Path, rel: &str, from: &str, to: &str) {
    let p = ws.join(rel);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{rel}: {e}"));
    assert!(text.contains(from), "{rel} does not hold `{from}`");
    std::fs::write(&p, text.replacen(from, to, 1)).unwrap_or_else(|e| panic!("{rel}: {e}"));
}

/// `qz check`: the exit status and everything printed.
fn check(ws: &Path) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("check")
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

#[test]
fn an_unregistered_attribute_on_a_test_is_r10202() {
    for attr in ["#[bogus]", "#[trace]", "#[stage(1)]"] {
        let ws = scratch("attr_test");
        edit(
            &ws,
            TESTS,
            "test blink_toggles",
            &format!("{attr}\ntest blink_toggles"),
        );
        let (exit, out) = check(&ws);
        assert_eq!(exit, 1, "{attr}: {out}");
        assert!(out.contains("R10202 directive_unknown"), "{attr}: {out}");
    }
}

#[test]
fn an_unregistered_attribute_on_a_program_item_is_r10202() {
    let ws = scratch("attr_task");
    edit(&ws, SRC, "task blink", "#[bogus]\ntask blink");
    let (exit, out) = check(&ws);
    assert_eq!(exit, 1, "{out}");
    assert!(out.contains("R10202 directive_unknown"), "{out}");
    assert!(out.contains("blinky.qz:"), "{out}");
}

#[test]
fn a_supervised_task_with_no_run_line_is_r20201() {
    let ws = scratch("no_run");
    edit(&ws, SRC, "run blink(", "// run blink(");
    let (exit, out) = check(&ws);
    assert_eq!(exit, 1, "{out}");
    assert!(out.contains("R20201 name_unresolved"), "{out}");
    assert!(out.contains("no `run` line"), "{out}");
}

#[test]
fn one_pin_passed_to_two_run_lines_is_q43001() {
    let ws = scratch("two_owners");
    edit(
        &ws,
        SRC,
        "run blink(",
        "run blink(board.led) every 250ms budget 20us;\nrun blink(",
    );
    let (exit, out) = check(&ws);
    assert_eq!(exit, 1, "{out}");
    assert!(out.contains("Q43001 resource_taken_twice"), "{out}");
    assert!(out.contains("board.led"), "{out}");
}

/// Blinky's waiver with the given `expires:` string.
fn with_expiry(name: &str, date: &str) -> (i32, String) {
    let ws = scratch(name);
    edit(&ws, SRC, "2027-12-31", date);
    check(&ws)
}

#[test]
fn an_expires_that_is_no_date_is_q10211() {
    for date in ["banana", "..", "2026-02-30", "2027-1-1"] {
        let (exit, out) = with_expiry("no_date", date);
        assert_eq!(exit, 1, "{date}: {out}");
        assert!(
            out.contains("Q10211 waiver_expires_missing"),
            "{date}: {out}"
        );
    }
}

#[test]
fn a_past_expires_is_reported_as_r25904_and_does_not_fail_check() {
    let (exit, out) = with_expiry("past", "2001-01-01");
    assert_eq!(exit, 0, "{out}");
    assert!(out.contains("R25904 waiver_expired"), "{out}");
    assert!(out.contains("startup.identity"), "{out}");
    let (exit, out) = with_expiry("future", "2099-12-31");
    assert_eq!(exit, 0, "{out}");
    assert!(!out.contains("R25904"), "{out}");
}

#[test]
fn a_missing_architecture_package_is_q07009_with_every_placeholder_filled() {
    let ws = scratch("no_arch");
    edit(&ws, "lithos.toml", "\"lib.arm\" = ", "# \"lib.arm\" = ");
    let (exit, out) = check(&ws);
    assert_eq!(exit, 1, "{out}");
    let line = out
        .lines()
        .find(|l| l.contains("Q07009 hardware_absent"))
        .unwrap_or_else(|| panic!("{out}"));
    assert!(!line.contains('<'), "{line}");
}
