//! The float class, float equality and width cases of the kernel numerics (quartzite 9.1, 10.1,
//! 3.1; lithos 4.2), run on the board of `examples/bldc_esc`: each case fragment follows that
//! firmware's preamble in a scratch copy of the workspace, and `qz check` refuses the `refuse`
//! side at the stated place and accepts the other.
//!
//! `RUN` holds the cases whose emitter is built and must pass. `PENDING` holds the cases whose
//! emitter is not built yet (`red-until`): they run under `--run-ignored ignored-only` and show the
//! red set (found by the discovery run: none of the six cases passes both sides today, so `RUN`
//! is empty). The emitter ticket that builds a code moves its rows from `PENDING` to `RUN`.

use std::path::{Path, PathBuf};
use std::process::Command;

use quartzite_corpus::repo_root;

/// Cases whose emitter is built: refused at the stated place with its words, accepted on the twin.
const RUN: [&str; 0] = [];

/// `(case_dir, needs)`: cases whose emitter is not built.
const PENDING: [(&str, &str); 6] = [
    (
        "lithos/R25506_float_equality",
        "float types (`f32`) are not built in fn bodies; emitter ticket unfiled: R25506",
    ),
    (
        "lithos/R25506_float_equality__not_equal",
        "float types (`f32`) are not built in fn bodies; emitter ticket unfiled: R25506",
    ),
    (
        "lithos/R25502_float_class_implicit",
        "`ieee f32` and `f32` are not built in fn bodies; emitter ticket unfiled: R25502",
    ),
    (
        "lithos/R25503_float_class_crossing",
        "`f32` and `f64` are not built in fn bodies; emitter ticket unfiled: R25503",
    ),
    (
        "lithos/R25101_intermediate_over_64",
        "refuse is built (R25101 fires); the accept twin needs the named wide primitive `mul_div`, which is not built: emitter ticket unfiled: R25101",
    ),
    (
        "lithos/R25104_intermediate_over_budget",
        "`budget` is not a built item and `u32.low_bits` is not built; emitter ticket unfiled: R25104",
    ),
];

const CODES_MD: &str = include_str!("../../../../docs/spec/CODES.md");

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

/// A scratch copy of the ESC workspace with the netlist of its board written. The prelude stays
/// beside the fragments (they are `fn` items); the member tests that name its `refs` go.
fn workspace(tag: &str) -> PathBuf {
    let ws = std::env::temp_dir().join(format!("qz_num_{}_{tag}", std::process::id()));
    clean(&ws);
    copy_dir(&repo_root().join("examples/bldc_esc"), &ws);
    clean(&ws.join(".lithos"));
    clean(&ws.join("firmware/tests"));
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    // The netlist of `board/esc_a.cup`, which `examples.rs` holds equal to what it compiles to.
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

/// `qz check` of `firmware` as `firmware/esc.qz` in `ws`: the exit code and the output.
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

/// Runs the cases `<product>/<name>` of `conformance/` in the scratch workspace `ws`: the refuse
/// side is refused at its stated place with its words, the accept side is accepted. Returns what
/// went wrong.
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
        let mut wanted = vec![code.clone(), place];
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

fn run_listed(tag: &str, names: &[&str]) {
    let ws = workspace(tag);
    let failures = run_cases(&ws, names);
    clean(&ws);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn numeric_run_cases() {
    run_listed("run", &RUN);
}

#[test]
#[ignore = "red-until: emitter not built (see PENDING needs)"]
fn numeric_pending_cases() {
    let names: Vec<&str> = PENDING.iter().map(|(n, _)| *n).collect();
    run_listed("pending", &names);
}

/// A row of CODES.md names `code` with `slug`.
fn codes_row(code: &str, slug: &str) -> bool {
    CODES_MD.contains(&format!("| `{code} {slug}` |"))
}

#[test]
fn numeric_pending_are_well_formed() {
    let mut bad = Vec::new();
    for (name, needs) in PENDING {
        let case = repo_root().join("conformance").join(name);
        let expect = std::fs::read_to_string(case.join("expect.toml")).unwrap_or_default();
        let ok = case.join("refuse/src/main.qz").is_file()
            && case.join("accept/src/main.qz").is_file()
            && !expect.contains("status = \"stub\"")
            && !needs.is_empty()
            && strings_opt(&expect, "code")
                .zip(strings_opt(&expect, "slug"))
                .is_some_and(|(c, s)| codes_row(&c, &s));
        if !ok {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "not well formed: {bad:?}");
}

/// The first string of `key` in an `expect.toml`, when it has one.
fn strings_opt(expect: &str, key: &str) -> Option<String> {
    expect
        .lines()
        .any(|l| l.starts_with(&format!("{key} = ")))
        .then(|| strings(expect, key).remove(0))
}
