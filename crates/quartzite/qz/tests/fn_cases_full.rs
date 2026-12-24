//! The 17 full quartzite `fn` and `const` cases (numerics, shape and outcome rows, quartzite 3.1,
//! 5, 7, 9, 25.7, 25.8) that no other test ran. Each fragment follows the preamble of
//! `examples/bldc_esc` in a scratch copy of the workspace, and `qz check` refuses the `refuse`
//! side at the stated place with the stated code and accepts the other side.
//!
//! `RUN` holds the cases whose check is built. `PENDING` holds `(case, needs)` rows whose
//! emitter is not built: an ignored test runs them so that building a check shows green, and a
//! green test keeps the rows well formed. An emitter ticket moves its row from `PENDING` to `RUN`.

use std::path::{Path, PathBuf};
use std::process::Command;

use quartzite_corpus::repo_root;

/// Cases whose refuse and accept sides behave as stated.
const RUN: [&str; 0] = [];

/// Cases whose check is not built: `(case, needs)`. The comment above each row is what `qz check`
/// printed on the discovery run (2026-12-18) and is the starting point of its emitter ticket. None
/// of the 17 passes: every case needs a feature the toolchain reads but does not build.
const PENDING: [(&str, &str); 17] = [
    // observed: refuse and accept both exit 3: qz: not built: `fn` is not built by this toolchain (item read, no image holds it)
    (
        "quartzite/Q25207_logic_op_non_bool",
        "emitter ticket unfiled: Q25207",
    ),
    // observed: refuse and accept both exit 3: qz: not built: `fn` is not built by this toolchain (item read, no image holds it)
    (
        "quartzite/Q25208_bitwise_op_on_bool",
        "emitter ticket unfiled: Q25208",
    ),
    // observed: refuse and accept both exit 3: qz: not built: `fn` is not built by this toolchain (item read, no image holds it)
    (
        "quartzite/Q25209_condition_not_bool",
        "emitter ticket unfiled: Q25209",
    ),
    // observed: both sides exit 1: R20201 name_unresolved at 11:1, the type `wrappingu16` is neither a std type nor a layout (the `wrapping` type prefix is not read)
    (
        "quartzite/Q25215_wrapping_division",
        "emitter ticket unfiled: Q25215",
    ),
    // observed: both sides exit 1: R20201 name_unresolved at 11:1 for the type `be16` (wire integer types not known)
    (
        "quartzite/Q25216_wire_int_order",
        "emitter ticket unfiled: Q25216",
    ),
    // observed: both sides exit 3: qz: not built: `steps` at 11:4 (fn body with this signature not built)
    (
        "quartzite/Q25305_duration_runtime_slash",
        "emitter ticket unfiled: Q25305",
    ),
    // observed: both sides exit 1: R20201 name_unresolved at 11:1 for the type `f32` (float types not known)
    (
        "quartzite/Q25502_implicit_int_float_conversion",
        "emitter ticket unfiled: Q25502",
    ),
    // observed: both sides exit 1: R20201 name_unresolved at 11:1 for the types `u32` and `f32`
    (
        "quartzite/Q25504_int_to_float_rounding_missing",
        "emitter ticket unfiled: Q25504",
    ),
    // observed: refuse side EXITS 0 (silent accept of `const n: u8 = 300;`, no Q25102; the const is not checked): a fail-open gap
    (
        "quartzite/Q25102_const_not_fit_destination",
        "emitter ticket unfiled: Q25102",
    ),
    // observed: both sides exit 3: qz: not built: `const` is not built by this toolchain (11:1)
    (
        "quartzite/Q25103_const_not_integer",
        "emitter ticket unfiled: Q25103",
    ),
    // observed: both sides exit 3: qz: not built: `shift` at 11:4
    (
        "quartzite/Q25706_shape_broadcast",
        "emitter ticket unfiled: Q25706",
    ),
    // observed: both sides exit 1: R20201 name_unresolved at 11:1 for the type `u4`
    (
        "quartzite/Q25707_slice_notation_wrong",
        "emitter ticket unfiled: Q25707",
    ),
    // observed: both sides exit 3: qz: not built: `type` item at 11:1
    (
        "quartzite/Q25709_vec_entry_name_duplicate",
        "emitter ticket unfiled: Q25709",
    ),
    // observed: both sides exit 3: qz: not built: `first` at 12:4
    (
        "quartzite/Q25801_pipe_head_fallible",
        "emitter ticket unfiled: Q25801",
    ),
    // observed: both sides exit 3: qz: not built: `error` item at 11:1
    (
        "quartzite/Q25805_try_member_not_in_set",
        "emitter ticket unfiled: Q25805",
    ),
    // observed: both sides exit 3: qz: not built: `error` item at 11:1
    (
        "quartzite/Q25807_try_in_no_set_function",
        "emitter ticket unfiled: Q25807",
    ),
    // observed: refuse exits 3 (qz: not built: `read` at 11:4); accept exits 3 (`error` item at 11:1)
    (
        "quartzite/Q25813_error_set_undeclared",
        "emitter ticket unfiled: Q25813",
    ),
];

const CODES: &str = include_str!("../../../../docs/spec/CODES.md");

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Removes a scratch directory left by an earlier run.
fn clean(dir: &Path) {
    if dir.exists() {
        std::fs::remove_dir_all(dir).expect("the scratch directory is removed");
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for e in std::fs::read_dir(from).expect("a directory") {
        let p = e.expect("an entry").path();
        let dst = to.join(p.file_name().expect("a name"));
        if p.is_dir() {
            copy_dir(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).expect("copy");
        }
    }
}

/// A scratch copy of the ESC workspace with the netlist of its board written and the shipped
/// prelude kept beside the fragments (they are `fn` items).
fn workspace(tag: &str) -> PathBuf {
    let ws = std::env::temp_dir().join(format!("qz_fnfull_{}_{tag}", std::process::id()));
    clean(&ws);
    copy_dir(&repo_root().join("examples/bldc_esc"), &ws);
    clean(&ws.join(".lithos"));
    clean(&ws.join("firmware/tests"));
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::copy(
        repo_root().join("conformance/quartzite/_fixtures/bldc_esc/board_netlist.lart"),
        run.join("esc_a@r1.board_netlist.lart"),
    )
    .expect("the netlist");
    ws
}

/// The `use`, `policy` and `runtime` items of the shipped firmware and its reset-cause `let`.
fn preamble(firmware: &str) -> String {
    let end = firmware.find("let cause").expect("the first let");
    format!("{}let cause = board.reset_cause;\n", &firmware[..end])
}

/// `qz check` in `ws` on `firmware`: the exit code and the output.
fn check(ws: &Path, firmware: &str) -> (Option<i32>, String) {
    std::fs::write(ws.join("firmware/esc.qz"), firmware).expect("write");
    let out = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("check")
        .current_dir(ws)
        .output()
        .expect("qz runs");
    let all = [out.stdout, out.stderr].concat();
    (
        out.status.code(),
        String::from_utf8_lossy(&all).into_owned(),
    )
}

/// The value of `key = "..."` or the strings of `key = [..]` in an `expect.toml`.
fn strings(expect: &str, key: &str) -> Vec<String> {
    let line = expect
        .lines()
        .find(|l| l.starts_with(&format!("{key} = ")))
        .unwrap_or_else(|| panic!("no `{key}` in {expect}"));
    line.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Runs the cases `<product>/<name>` in the scratch workspace `ws`: the refuse side is refused at
/// its stated place with its code and words, the accept side is accepted. Returns what went wrong.
fn run_cases(ws: &Path, names: &[&str]) -> Vec<String> {
    let preamble = preamble(&read(&ws.join("firmware/esc.qz")));
    let offset = preamble.lines().count();
    let mut failures = Vec::new();
    for name in names {
        let case = repo_root().join("conformance").join(name);
        let expect = read(&case.join("expect.toml"));
        let code = strings(&expect, "code").remove(0);
        let at = strings(&expect, "at").remove(0);
        let mut parts = at.rsplitn(3, ':');
        let col = parts.next().expect("a column");
        let line: usize = parts.next().and_then(|l| l.parse().ok()).expect("a line");
        let side = |s: &str| format!("{preamble}{}", read(&case.join(s).join("src/main.qz")));

        let (status, out) = check(ws, &side("refuse"));
        let place = format!("--> firmware/esc.qz:{}:{col}\n", line + offset);
        let mut wanted = vec![code, place];
        wanted.extend(strings(&expect, "message_contains"));
        if status == Some(0) || wanted.iter().any(|w| !out.contains(w.as_str())) {
            failures.push(format!(
                "{name} refuse: want {wanted:?}, got {status:?}\n{out}"
            ));
        }
        let (status, out) = check(ws, &side("accept"));
        if status != Some(0) {
            failures.push(format!("{name} accept: got {status:?}\n{out}"));
        }
    }
    failures
}

#[test]
fn fn_full_run_cases() {
    let ws = workspace("run");
    let failures = run_cases(&ws, &RUN);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

#[test]
#[ignore = "red-until: emitter not built (see PENDING needs)"]
fn fn_full_pending_cases() {
    let ws = workspace("pending");
    let names: Vec<&str> = PENDING.iter().map(|(n, _)| *n).collect();
    let failures = run_cases(&ws, &names);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    clean(&ws);
}

#[test]
fn fn_full_pending_are_well_formed() {
    for (name, needs) in PENDING {
        let case = repo_root().join("conformance").join(name);
        for side in ["refuse", "accept"] {
            assert!(
                case.join(side).join("src").is_dir(),
                "{name}: no {side}/src"
            );
        }
        let expect = read(&case.join("expect.toml"));
        assert!(!expect.contains("status = \"stub\""), "{name} is a stub");
        let code = strings(&expect, "code").remove(0);
        let slug = strings(&expect, "slug").remove(0);
        assert!(
            CODES.contains(&format!("| `{code} {slug}` |")),
            "{name}: {code} {slug} is not a CODES.md row"
        );
        assert!(
            needs.contains(&code),
            "{name}: needs names no code: {needs}"
        );
    }
}
