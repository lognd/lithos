//! `cup check`: the workspace on disk to the published `board_netlist` (lithos 10.1,
//! Publish; cuprite 7.12).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BOARD: &str = include_str!("../../cuprite-board/tests/data/led_board.cup");
const OUT: &str = ".lithos/run/board/cuprite/sensor_board@b.board_netlist.lart";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("a parent")).expect("create");
    fs::write(path, text).expect("write");
}

/// A fresh workspace with one cuprite member and the three fixture packages.
fn workspace(name: &str, board: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cup-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mut manifest = format!(
        r#"edition = "0.1"

[workspace]
members = ["board"]

[toolchain]
lithos = "0.1.0"
build = {{ "x86_64-linux" = "sha256:{}" }}

[dependencies]
"#,
        "0".repeat(64)
    );
    let pkgs = [
        (
            "lib.st",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.st/facets.cupp"),
        ),
        (
            "lib.fx",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp"),
        ),
        (
            "lib.generic",
            include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp"),
        ),
    ];
    for (pkg, facets) in pkgs {
        let _ = writeln!(
            manifest,
            "\"{pkg}\" = {{ version = \"0.1.0\", path = \"pkgs/{pkg}\" }}"
        );
        write(&root, &format!("pkgs/{pkg}/facets.cupp"), facets);
    }
    write(&root, "lithos.toml", &manifest);
    write(&root, "board/sensor_board.cup", board);
    root
}

fn cup(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cup"))
        .args(args)
        .current_dir(root.join("board"))
        .output()
        .expect("cup runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn check_publishes_the_netlist_and_names_what_it_did_not_check() {
    let root = workspace("ok", BOARD);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let carry = fs::read(root.join(OUT)).expect("published");
    assert!(carry.starts_with(b"lart 1\n"));
    assert!(text(&out.stdout).contains(OUT), "{}", text(&out.stdout));
    assert!(text(&out.stderr).contains("not checked: erc"));
    let again = cup(&root, &["check", "sensor_board"]);
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(fs::read(root.join(OUT)).expect("published"), carry);
}

#[test]
fn a_wrong_board_is_refused_and_leaves_no_netlist() {
    let root = workspace("wrong", BOARD);
    assert_eq!(cup(&root, &["check"]).status.code(), Some(0));
    let bad = BOARD.replace("u2.pa5 as gpio.out", "u2.pa99 as gpio.out");
    write(&root, "board/sensor_board.cup", &bad);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stdout).contains("R20201 name_unresolved"));
    assert!(!root.join(OUT).exists(), "an earlier netlist must not stay");
}

#[test]
fn an_unbuilt_construct_and_an_unbuilt_verb_exit_3() {
    let bad = BOARD.replace("part u9: vsrc;", "part u9: generic.resistor { r: 1kohm }");
    let root = workspace("unbuilt", &bad);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(3));
    let err = text(&out.stderr);
    assert!(err.starts_with("board/sensor_board.cup:"), "{err}");
    assert!(err.contains("cup: not built: a `generic` part"), "{err}");
    assert!(!root.join(OUT).exists());
    let out = cup(&root, &["export", "kicad", "sensor_board"]);
    assert_eq!(out.status.code(), Some(3));
    assert!(text(&out.stderr).contains("cup: not built: the verb `export`"));
}

#[test]
fn an_unknown_argument_and_an_unknown_board_are_refused() {
    let root = workspace("args", BOARD);
    for args in [&["frobnicate"][..], &["check", "no_board"]] {
        let out = cup(&root, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(text(&out.stdout).contains("M00104 argument_unresolved"));
    }
}
