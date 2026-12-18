//! Q7 (decision N14-L502, code M00129): the opt-in `--deny-unchecked` of `qz check` and
//! `qz build`. Any item the run reports unchecked is refused, fail closed; without the flag the
//! exit is unchanged. `check` reports the claims of the `unchecked claims` line; `build` adds the
//! `not a release input` list, which no build of this toolchain leaves empty (the command line
//! alone adds `toolchain_pin`, `package_hash`, `lock` and more), so a build with the flag always
//! refuses and has no success path. Run through the binary on a scratch copy of `examples/blinky`.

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
            "qz_deny_{name}_{}_{}",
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

/// The exit code, stdout and stderr of `qz <args>` in `ws`.
fn qz(ws: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .args(args)
        .current_dir(ws)
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    (
        o.status.code().expect("an exit code"),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

const CLAIMS: &str = "unmodelled eps { drift: param on led = band(+-1) source(\"x\") retire: bench(b) }\n\
    variant release within(eps);\n\
    require lit: led implies led observe [led, no_such_name] evidence ev_none;\n\
    progress alive: on no_such_obs within 100ms;\n";

const ELF: &str = "derived/quartzite/blinky/@default.elf";

#[test]
fn check_with_claims_is_refused_naming_the_claims_and_changes_nothing_without_the_flag() {
    let ws = scratch("check_claims", CLAIMS);
    let (code, _, err) = qz(&ws, &["check"]);
    assert_eq!(code, 0, "no flag, no change: {err}");
    let (code, out, err) = qz(&ws, &["check", "--deny-unchecked"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("M00129 unchecked_denied"), "{out}");
    assert!(out.contains("unchecked claims"), "{out}");
    assert!(out.contains("blinky"), "the subject: {out}");
}

#[test]
fn check_without_a_claim_passes_with_the_flag() {
    let ws = scratch("check_none", "");
    let (code, out, err) = qz(&ws, &["check", "--deny-unchecked"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!out.contains("M00129"), "{out}");
}

#[test]
fn build_with_the_flag_always_refuses_and_removes_an_earlier_artifact() {
    for (name, claims) in [("build_claims", CLAIMS), ("build_none", "")] {
        let ws = scratch(name, claims);
        let (code, _, err) = qz(&ws, &["build"]);
        assert_eq!(code, 0, "{name}: plain build: {err}");
        assert!(ws.join(ELF).exists(), "{name}: the plain build publishes");
        let (code, out, err) = qz(&ws, &["build", "--deny-unchecked"]);
        assert_eq!(code, 1, "{name}: {out}{err}");
        assert!(out.contains("M00129 unchecked_denied"), "{name}: {out}");
        assert!(out.contains("toolchain_pin"), "{name}: {out}");
        assert!(
            !ws.join(ELF).exists(),
            "{name}: an earlier image is removed"
        );
        assert!(
            !err.contains("not a release input"),
            "{name}: nothing was written: {err}"
        );
    }
}

#[test]
fn the_flag_order_is_free_and_json_names_the_code() {
    let ws = scratch("order", "");
    for args in [
        &["--deny-unchecked", "build"][..],
        &["build", "--deny-unchecked"][..],
        &["build", "--deny-unchecked", "--format", "json"][..],
    ] {
        let (code, out, err) = qz(&ws, args);
        assert_eq!(code, 1, "{args:?}: {out}{err}");
        assert!(out.contains("M00129"), "{args:?}: {out}");
    }
    let (code, out, _) = qz(&ws, &["check", "--deny-unchecked", "--format", "json"]);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_repeated_flag_is_argument_unresolved() {
    let ws = scratch("twice", CLAIMS);
    let (code, out, _) = qz(&ws, &["check", "--deny-unchecked", "--deny-unchecked"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("M00104"), "{out}");
    assert!(!out.contains("M00129"), "{out}");
}
