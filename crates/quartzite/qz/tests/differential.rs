// frob:accept SYS013 because="the test builds the workspace with the real qz and byte-compares the image with the conformance runner (lithos-conformance); qz carries no library edge to it outside tests; drop when the carry flow is declared"
//! The erasure differential of CANON K80 edit (b) on the quartzite build (lithos 11.11,
//! differential cases; `R26345 erasure_violated`).
//!
//! `a/` is the workspace of `examples/bldc_esc`; `b/` is `a/` with its one `require` row deleted
//! (a claim row: `proves` and `evidence` go with it). Both are built with the real `qz`; the
//! loadable bytes of the image must be equal and equal the golden hash recorded in
//! `conformance/quartzite/_fixtures/differential/esc_noclaims/golden.txt`. A mismatch, a wrong
//! golden and a missing golden each fail. The check step is `qz check`: the `lithos check` verb is
//! not built (it exits 3), so the case of the corpus stays a stub until it is.

use std::path::{Path, PathBuf};

use lithos_conformance::differential::{Member, Plan, run_differential};
use lithos_conformance::runner::{Outcome, ProcessInvoker};
/// The repository root, from this crate's own manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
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

fn golden_dir() -> PathBuf {
    repo_root().join("conformance/quartzite/_fixtures/differential/esc_noclaims")
}

/// A differential case directory: `a/` the example, `b/` the example after `edit`, and the
/// golden text `golden` when given. Both sides hold the netlist of the board.
fn case(tag: &str, golden: Option<&str>, edit: impl Fn(&Path)) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qz_diff_{}_{tag}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clean");
    }
    for side in ["a", "b"] {
        let ws = dir.join(side);
        copy_dir(&repo_root().join("examples/bldc_esc"), &ws);
        for stale in [".lithos", "derived"] {
            if ws.join(stale).exists() {
                std::fs::remove_dir_all(ws.join(stale)).expect("clean");
            }
        }
        let run = ws.join(".lithos/run/board/cuprite");
        std::fs::create_dir_all(&run).expect("mkdir");
        std::fs::copy(
            repo_root().join("conformance/quartzite/_fixtures/bldc_esc/board_netlist.lart"),
            run.join("esc_a@r1.board_netlist.lart"),
        )
        .expect("the netlist");
    }
    edit(&dir.join("b"));
    if let Some(text) = golden {
        std::fs::write(dir.join("golden.txt"), text).expect("golden");
    }
    dir
}

/// Edit (b): delete the claim rows (here the one `require` line).
fn delete_claims(ws: &Path) {
    let path = ws.join("firmware/esc.qz");
    let text = std::fs::read_to_string(&path).expect("esc.qz");
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with("require "))
        .collect();
    assert_eq!(
        kept.len() + 1,
        text.lines().count(),
        "exactly one require row"
    );
    std::fs::write(path, kept.join("\n") + "\n").expect("write");
}

fn plan() -> Plan {
    let qz = env!("CARGO_BIN_EXE_qz").to_owned();
    Plan {
        checks: vec![vec![qz.clone(), "check".to_owned()]],
        members: vec![Member {
            name: "firmware".to_owned(),
            build: vec![qz, "build".to_owned()],
            image: PathBuf::from("derived/quartzite/firmware/@default.elf"),
        }],
    }
}

fn run(dir: &Path) -> Outcome {
    let env: Vec<_> = std::env::vars_os()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v))
        .collect();
    run_differential(dir, &plan(), &env, &ProcessInvoker)
}

fn golden() -> String {
    std::fs::read_to_string(golden_dir().join("golden.txt")).expect("the committed golden")
}

fn failure(o: &Outcome) -> String {
    match o {
        Outcome::Fail(m) => m.join("\n"),
        other => panic!("want a failure, got {other:?}"),
    }
}

#[test]
fn deleting_the_claim_rows_leaves_the_image_and_it_equals_the_golden() {
    let dir = case("pass", Some(&golden()), delete_claims);
    assert_eq!(run(&dir), Outcome::Pass);
}

#[test]
fn an_edit_that_changes_the_image_fails_as_erasure_violated() {
    let dir = case("differs", Some(&golden()), |ws| {
        delete_claims(ws);
        let p = ws.join("firmware/prelude.qz");
        let text = std::fs::read_to_string(&p).expect("prelude");
        assert!(text.contains("limits: -12V..=12V"));
        std::fs::write(&p, text.replace("limits: -12V..=12V", "limits: -11V..=11V")).expect("w");
    });
    let msg = failure(&run(&dir));
    assert!(msg.contains("R26345 erasure_violated"), "{msg}");
}

#[test]
fn a_wrong_golden_fails() {
    let wrong = golden().replace("97cf8dec", "00000000");
    let dir = case("wrong", Some(&wrong), delete_claims);
    let msg = failure(&run(&dir));
    assert!(msg.contains("differs from its golden"), "{msg}");
}

#[test]
fn a_missing_golden_fails() {
    let dir = case("missing", None, delete_claims);
    let msg = failure(&run(&dir));
    assert!(msg.contains("golden.txt"), "{msg}");
}
