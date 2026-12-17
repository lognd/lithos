//! The `unchecked claims:` line of `qz check` and `qz build` (decision N14-L475): the `require`,
//! `progress` and `variant` claims a program writes are read, not proved, and the names they
//! observe are read against the program and the board. Run through the binary on a scratch copy of
//! `examples/blinky`; nothing under `examples/` is written. The exit code is the one without the
//! line.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use quartzite_corpus as corpus;

const SRC: &str = "blinky/blinky.qz";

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

/// A scratch workspace of `examples/blinky` with `claims` appended to its program.
fn scratch(name: &str, claims: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir()
        .join(format!(
            "qz_claims_{name}_{}_{}",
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
    let src = dir.join(SRC);
    let mut text = std::fs::read_to_string(&src).expect("the program");
    text.push('\n');
    text.push_str(claims);
    std::fs::write(&src, text).expect("write the program");
    dir
}

/// The exit code, stdout and stderr of `qz <verb>` in `ws`.
fn qz(ws: &Path, verb: &str) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg(verb)
        .current_dir(ws)
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    (
        o.status.code().expect("an exit code"),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// The `unchecked claims:` line of a stderr, if it has one.
fn line(err: &str) -> Option<&str> {
    err.lines().find(|l| l.starts_with("unchecked claims:"))
}

const CLAIMS: &str = "unmodelled eps { drift: param on led = band(+-1) source(\"x\") retire: bench(b) }\n\
    variant release within(eps);\n\
    require lit: led implies led observe [led, no_such_name] evidence ev_none;\n\
    progress alive: on no_such_obs within 100ms;\n";

#[test]
fn a_program_without_a_claim_prints_no_claims_line() {
    let ws = scratch("none", "");
    for verb in ["check", "build"] {
        let (code, _, err) = qz(&ws, verb);
        assert_eq!(code, 0, "{verb}: {err}");
        assert!(line(&err).is_none(), "{verb}: {err}");
    }
}

#[test]
fn claims_are_counted_and_unresolved_names_are_listed_without_changing_the_exit() {
    let ws = scratch("some", CLAIMS);
    let want = "unchecked claims: 1 require, 1 progress, 1 variant claims are read, not proved; \
                3 observed names, 2 resolve to nothing in the program or the board (no Plant@1 \
                carry is read, so none is refused): no_such_name, no_such_obs; 1 evidence names \
                are not checked; none of them changes the exit code";
    for verb in ["check", "build"] {
        let (code, _, err) = qz(&ws, verb);
        assert_eq!(code, 0, "{verb}: {err}");
        assert_eq!(line(&err), Some(want), "{verb}: {err}");
    }
}

#[test]
fn a_claim_whose_names_all_resolve_lists_none() {
    let ws = scratch("all", "require lit: led implies led observe [led];\n");
    let (code, _, err) = qz(&ws, "check");
    assert_eq!(code, 0, "{err}");
    let l = line(&err).expect("a claims line");
    assert!(l.contains("1 observed names, 0 resolve to nothing"), "{l}");
    assert!(!l.contains("so none is refused):"), "{l}");
}
