//! Test plan row 45: an internal failure of `qz` is a tool defect, exit class 3 (lithos 10.1,
//! Exit codes and machine output; Outcomes without a code, N14-L426). Ticket ~DAKZGAD (WP-Q3).
//!
//! The panic is injected by the test hook `QZ_TEST_INJECT=panic`, read by debug builds only
//! (the build of `cargo test`); a release build has no hook (lithos 11.15, gate 4: hooks are
//! never in the shipped binary).

use std::process::Command;

fn qz_panicking(args: &[&str]) -> (String, String, i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .args(args)
        .current_dir(std::env::temp_dir())
        .env("QZ_TEST_INJECT", "panic")
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    (
        String::from_utf8(o.stdout).expect("UTF-8"),
        String::from_utf8(o.stderr).expect("UTF-8"),
        o.status.code().expect("an exit code"),
    )
}

/// Row 45: a panic inside `run` gives exit 3, one `qz: tool defect:` line and its note on
/// stderr, no panic message, and a summary with `exit: 3` in the JSON form.
#[test]
fn an_internal_failure_is_a_tool_defect_exit_3() {
    let (out, err, exit) = qz_panicking(&["check"]);
    assert_eq!(exit, 3, "stdout {out}\nstderr {err}");
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 2, "one defect line and its note: {err}");
    assert!(lines[0].starts_with("qz: tool defect: "), "{err}");
    assert_eq!(
        lines[1],
        "  = note: a defect or a limit of this toolchain, not an error in the workspace"
    );
    assert!(
        !err.contains("panicked at"),
        "the default hook is silenced: {err}"
    );
    assert_eq!(out, "check: 0 error, 0 report; exit 3\n");

    let (out, _, exit) = qz_panicking(&["build", "--format", "json"]);
    assert_eq!(exit, 3);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 1, "the summary only (N14-L426): {out}");
    let v: serde_json::Value = serde_json::from_str(lines[0]).expect("JSON");
    assert_eq!(v["summary"], true);
    assert_eq!(v["exit"], 3);
    assert_eq!(v["verb"], "build");
}
