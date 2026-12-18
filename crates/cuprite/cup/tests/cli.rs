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
    assert!(text(&out.stderr).contains("not checked: erc:E10, erc:E11, erc:E13"));
    assert!(
        !text(&out.stderr).contains("erc:E1,")
            && !text(&out.stderr).contains("erc:E3")
            && !text(&out.stderr).contains("erc:E12"),
        "E1, E3, E4 and E12 run: {}",
        text(&out.stderr)
    );
    assert!(
        text(&out.stderr)
            .contains("unchecked claims: 0 require rows, 1 other rows, and 14 erc rows"),
        "{}",
        text(&out.stderr)
    );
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
    let bad = BOARD.replace("part u9: vsrc;", "part u9: generic.ferrite { z: 600ohm }");
    let root = workspace("unbuilt", &bad);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(3));
    let err = text(&out.stderr);
    assert!(err.starts_with("board/sensor_board.cup:"), "{err}");
    assert!(err.contains("cup: not built: `generic.ferrite`"), "{err}");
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

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create");
    for entry in fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let dest = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).expect("copy");
        }
    }
}

/// The `bldc_esc` example's board, on a copy of the example as a user would take it.
#[test]
fn the_bldc_esc_example_board_forms_its_netlist() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/bldc_esc");
    let root = std::env::temp_dir().join(format!("cup-{}-esc", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_tree(&example, &root);
    let _ = fs::remove_dir_all(root.join(".lithos"));
    let out = cup(&root, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}{}",
        text(&out.stdout),
        text(&out.stderr)
    );
    let carry = fs::read(root.join(".lithos/run/board/cuprite/esc_a@r1.board_netlist.lart"))
        .expect("published");
    let carry = text(&carry);
    assert!(carry.contains("lib.example.enc_hdr"), "{carry}");
    assert!(carry.contains("brake_sink: g_brl"), "{carry}");
    assert!(carry.contains("pwm_hi[0]: pwm_ah"), "{carry}");
}

const BLINK: &str = include_str!(
    "../../../../conformance/cuprite/C53603_layout_netlist_mismatch/accept/src/board.cup"
);
const BLINK_PCB: &str =
    include_str!("../../../../conformance/cuprite/_fixtures/kicad/10.0/blink.kicad_pcb");
const BLINK_SWAPPED: &str = include_str!(
    "../../../../conformance/cuprite/_fixtures/kicad/10.0/blink_led_reversed.kicad_pcb"
);

#[test]
fn check_compares_the_layout_file_the_board_names() {
    let root = workspace("layout_ok", BLINK);
    write(&root, "board/layout/blink.kicad_pcb", BLINK_PCB);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
    let err = text(&out.stderr);
    assert!(
        err.contains("layout compared with `board/layout/blink.kicad_pcb`"),
        "{err}"
    );
    assert!(err.contains("not compared:"), "{err}");

    let root = workspace("layout_bad", BLINK);
    write(&root, "board/layout/blink.kicad_pcb", BLINK_SWAPPED);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stdout));
    let so = text(&out.stdout);
    assert!(
        so.contains("C53603 layout_netlist_mismatch") && so.contains("led_a"),
        "{so}"
    );
    assert!(
        !root
            .join(".lithos/run/board/cuprite/blink@a.board_netlist.lart")
            .exists()
    );

    let root = workspace("layout_absent", BLINK);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
    assert!(
        text(&out.stderr).contains("layout not compared"),
        "{}",
        text(&out.stderr)
    );
}

/// The `bldc_esc` board with its bus divider as inline resistor parts: `cup check` says whether
/// the chain has a map, and why not.
fn esc_with_divider(name: &str, bottom: &str) -> Output {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/bldc_esc");
    let root = std::env::temp_dir().join(format!("cup-{}-{name}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).expect("clear the copy");
    }
    copy_tree(&example, &root);
    let stale = root.join(".lithos");
    if stale.exists() {
        fs::remove_dir_all(stale).expect("clear the cache");
    }
    let path = root.join("board/esc_a.cup");
    let board = fs::read_to_string(&path).expect("board").replace(
        "part r_vb: lib.example.r_10k_0603_0p1pct;",
        &format!("part r_vb: generic.resistor {{ {bottom} }}"),
    );
    let board = board.replace(
        "part r_vt: lib.example.r_100k_0603_0p1pct;",
        "part r_vt: generic.resistor { r: 100kohm +/- 0.1% ~ norm(3sigma) }",
    );
    fs::write(path, board).expect("write");
    cup(&root, &["check"])
}

#[test]
fn check_notes_the_sketch_parts_a_chain_map_is_read_over() {
    let out = esc_with_divider("inline_ok", "r: 10kohm +/- 0.1%");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let err = text(&out.stderr);
    assert!(
        err.contains("note: sense_chain.v_bus: map read over the stated bands of unpicked generic parts r_vt, r_vb (sketch)"),
        "{err}"
    );
}

#[test]
fn check_refuses_a_divider_resistor_with_no_tolerance() {
    let out = esc_with_divider("inline_notol", "r: 10kohm");
    assert_ne!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let err = text(&out.stderr);
    assert!(text(&out.stdout).contains("C51401 untyped_value"), "{err}");
}

#[test]
fn check_says_why_a_chain_has_no_map() {
    let out = esc_with_divider("inline_bound", "r: >= 10kohm");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let err = text(&out.stderr);
    assert!(err.contains("note: sense_chain.v_bus: no transfer map: stage `div`, bottom: generic part `r_vb` states `r: >= 10kohm` with no tolerance"), "{err}");
}

#[test]
fn unchecked_requires_are_counted_and_do_not_change_the_exit_code() {
    let extra = "    require budget: v3v3.i_load <= 1mA over power_mode;\n    require budget2: v3v3.i_load <= 2mA over power_mode;\n";
    let with = BOARD.replacen(
        "    unused u2: analog;",
        &format!("{extra}    unused u2: analog;"),
        1,
    );
    assert_ne!(with, BOARD, "the edit applies");
    let root = workspace("counted", &with);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("unchecked claims: 2 require rows"),
        "{}",
        text(&out.stderr)
    );
}

// Q7 (N14-L502): `--deny-unchecked` turns every item the run reports unchecked into a refusal.

#[test]
fn deny_unchecked_refuses_the_erc_rows_it_never_runs_and_publishes_nothing() {
    let root = workspace("deny_erc", BOARD);
    assert_eq!(cup(&root, &["check"]).status.code(), Some(0));
    assert!(root.join(OUT).exists(), "the plain check publishes");
    let out = cup(&root, &["check", "--deny-unchecked"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stderr));
    let so = text(&out.stdout);
    assert!(so.contains("M00129 unchecked_denied"), "{so}");
    assert!(so.contains("sensor_board@b"), "{so}");
    assert!(so.contains("erc:E2"), "{so}");
    assert!(so.contains("erc:E26"), "{so}");
    assert!(
        !root.join(OUT).exists(),
        "a denied run leaves no netlist, not even an earlier one"
    );
}

#[test]
fn a_board_that_states_no_unproved_row_prints_none_and_counts_the_base_rows() {
    // N14-L507: the set is computed per board; with no row run yet that can be unproved or have
    // no subject, the line is the base list and nothing is claimed checked.
    let root = workspace("erc_base", BOARD);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let se = text(&out.stderr);
    assert!(!se.contains("unproved"), "{se}");
    assert!(!se.contains("checked: no subject"), "{se}");
    assert!(se.contains("and 14 erc rows;"), "{se}");
}

#[test]
fn deny_unchecked_names_each_unchecked_require_row() {
    let extra = "    require budget: v3v3.i_load <= 1mA over power_mode;\n";
    let with = BOARD.replacen(
        "    unused u2: analog;",
        &format!("{extra}    unused u2: analog;"),
        1,
    );
    assert_ne!(with, BOARD, "the edit applies");
    let root = workspace("deny_req", &with);
    let out = cup(&root, &["check", "--deny-unchecked"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stderr));
    let so = text(&out.stdout);
    assert!(so.contains("M00129 unchecked_denied"), "{so}");
    assert!(so.contains("require"), "{so}");
    assert!(!root.join(OUT).exists());
}

#[test]
fn the_flag_is_taken_before_or_after_the_board_and_never_twice() {
    let root = workspace("deny_args", BOARD);
    for args in [
        &["check", "--deny-unchecked", "sensor_board"][..],
        &["check", "sensor_board", "--deny-unchecked"][..],
    ] {
        let out = cup(&root, args);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{args:?}: {}",
            text(&out.stderr)
        );
        assert!(text(&out.stdout).contains("M00129 unchecked_denied"));
    }
    let twice = cup(&root, &["check", "--deny-unchecked", "--deny-unchecked"]);
    assert_eq!(twice.status.code(), Some(1));
    assert!(text(&twice.stdout).contains("M00104 argument_unresolved"));
}

#[test]
fn without_the_flag_the_exit_and_the_published_netlist_are_unchanged() {
    let root = workspace("deny_off", BOARD);
    let out = cup(&root, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(root.join(OUT).exists());
    assert!(!text(&out.stdout).contains("M00129"));
}

/// lithos 10.1 global flags: `cup --version` prints `cup <version> build=none` (a build that is
/// not an extracted release tree, N14-L425), needs no workspace and exits 0, as `qz` does.
#[test]
fn version_prints_the_form_10_1_decides() {
    let bare = std::env::temp_dir();
    let out = Command::new(env!("CARGO_BIN_EXE_cup"))
        .arg("--version")
        .current_dir(&bare)
        .output()
        .expect("cup runs");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        format!("cup {} build=none\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(out.stderr.is_empty());
}

/// `--version` takes no verb and no `--deny-unchecked` (the `qz` rule): M00104.
#[test]
fn version_with_a_verb_or_a_flag_is_refused_as_m00104() {
    let root = workspace("version_mix", BOARD);
    for args in [
        &["check", "--version"][..],
        &["--version", "check"][..],
        &["--version", "--deny-unchecked"][..],
        &["--version", "--version"][..],
    ] {
        let out = cup(&root, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(
            text(&out.stdout).contains("M00104 argument_unresolved"),
            "{args:?}"
        );
    }
}

/// `--format text` is the default: the same bytes with and without it, on any verb outcome.
#[test]
fn format_text_is_the_default() {
    let root = workspace("fmt_text", BOARD);
    let plain = cup(&root, &["check"]);
    let named = cup(&root, &["check", "--format", "text"]);
    assert_eq!(plain.status.code(), Some(0), "{}", text(&plain.stderr));
    assert_eq!(named.status.code(), Some(0));
    assert_eq!(plain.stdout, named.stdout);
    assert!(text(&named.stdout).contains("check: 0 error, 0 report; exit 0"));
    // the flag may come before the verb and after the board
    let before = cup(&root, &["--format", "text", "check"]);
    assert_eq!(before.stdout, plain.stdout);
}

/// `--format json`: one JSON object per stdout line, every one carrying `"v":1`, a clean run
/// printing exactly one summary object with zero counts (lithos 10.1, Machine output).
#[test]
fn format_json_prints_one_summary_object_for_a_clean_run() {
    let root = workspace("fmt_json", BOARD);
    let out = cup(&root, &["check", "--format", "json"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(root.join(OUT).exists());
    let stdout = text(&out.stdout);
    assert_eq!(
        stdout,
        "{\"v\":1,\"summary\":true,\"verb\":\"check\",\"selector\":null,\"counts\":{\"error\":0,\
         \"report\":0,\"proved\":0,\"graded\":0,\"unproved\":0,\"open_obligations\":0},\"exit\":0}\n"
    );
    // the `<subject> -> <path>` line is a log: it goes to stderr, never into the stream
    assert!(text(&out.stderr).contains(" -> "), "{}", text(&out.stderr));
}

/// A refusal under `--format json` is one diagnostic object, then the summary with its exit.
#[test]
fn format_json_prints_a_diagnostic_object_then_the_summary() {
    let root = workspace("fmt_json_refused", BOARD);
    for args in [
        &["check", "no_board", "--format", "json"][..],
        &["--format", "json", "frobnicate"][..],
    ] {
        let out = cup(&root, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let stdout = text(&out.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 2, "{args:?}: {stdout}");
        assert!(
            lines[0].starts_with("{\"v\":1,\"code\":\"M00104\",\"slug\":\"argument_unresolved\""),
            "{}",
            lines[0]
        );
        assert!(
            lines[1].starts_with("{\"v\":1,\"summary\":true,\"verb\":\"check\",\"selector\":null,"),
            "{}",
            lines[1]
        );
        assert!(
            lines[1].contains("\"counts\":{\"error\":1,\"report\":0,")
                && lines[1].ends_with("\"exit\":1}"),
            "{}",
            lines[1]
        );
    }
}

/// A `--format` with no value, an unknown value, a repeat or an `=` form is M00104; `records`
/// is the product protocol this build does not read (`not built`, exit class 3).
#[test]
fn a_bad_format_is_refused_as_m00104_and_records_is_not_built() {
    let root = workspace("fmt_bad", BOARD);
    for args in [
        &["check", "--format"][..],
        &["check", "--format", "--deny-unchecked"][..],
        &["check", "--format", "yaml"][..],
        &["check", "--format", "json", "--format", "text"][..],
        &["check", "--format=json"][..],
    ] {
        let out = cup(&root, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let shown = text(&out.stdout);
        assert!(
            shown.contains("M00104 argument_unresolved") || shown.contains("\"code\":\"M00104\""),
            "{args:?}: {shown}"
        );
        assert!(!root.join(OUT).exists(), "{args:?}");
    }
    let records = cup(&root, &["check", "--format", "records"]);
    assert_eq!(records.status.code(), Some(3));
    assert!(text(&records.stderr).contains("cup: not built: `--format records`"));
    assert!(!root.join(OUT).exists());
}
