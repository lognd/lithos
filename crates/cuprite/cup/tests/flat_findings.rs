//! A finding at a line of a module that a board places many times (cuprite 7.3, "The flat
//! board", last sentences): printed once with the path of the first instance and the number of
//! the others; `--format json` has one record per instance; a waiver in the module counts once
//! for each instance against `[policy] waivers`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("a parent")).expect("create");
    fs::write(path, text).expect("write");
}

/// A fresh workspace with one cuprite member, the `lib.fx` package and `policy` text.
fn workspace(name: &str, board: &str, policy: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cup-flat-{}-{name}", std::process::id()));
    let gone = fs::remove_dir_all(&root);
    assert!(
        gone.is_ok() || matches!(&gone, Err(e) if e.kind() == std::io::ErrorKind::NotFound),
        "{gone:?}"
    );
    let manifest = format!(
        "edition = \"0.1\"\n\n[workspace]\nmembers = [\"board\"]\n\n[toolchain]\nlithos = \"0.1.0\"\n\
         build = {{ \"x86_64-linux\" = \"sha256:{}\" }}\n\n[dependencies]\n\
         \"lib.fx\" = {{ version = \"0.1.0\", path = \"pkgs/lib.fx\" }}\n\n{policy}",
        "0".repeat(64)
    );
    write(&root, "lithos.toml", &manifest);
    write(&root, "pkgs/lib.fx/facets.cupp", FX);
    write(&root, "board/t.cup", board);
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

/// A module `chan` with `body`, placed `n` times by a board.
fn board(body: &str, n: usize) -> String {
    let mut insts = String::new();
    for i in 0..n {
        insts += &["  inst ch", &i.to_string(), " = chan();\n"].concat();
    }
    format!(
        "use lib.fx.fx_in;\nmodule chan() {{\n  {body}\n}}\n\nboard t rev a {{\n  boundary {{ temp_amb: -20degC..=60degC source \"fixture\" }}\n  \
         derating: none;\n  layout: none source \"fixture\";\n  power_mode run;\n{insts}}}\n"
    )
}

/// The pin `i` of the part of the module is left in no net.
const OPEN_PIN: &str = "part c: fx_in;";

/// Two inputs in one net with a counted waiver.
const WAIVED: &str = "part b: fx_in;\n  part c: fx_in;\n  net n: push_pull { b.i, c.i } assumed(floating_ok, because: \"strapped at test\", expires: \"2027-12-31\");";

#[test]
fn one_finding_for_eight_instances() {
    let root = workspace("eight", &board(OPEN_PIN, 8), "");
    let out = cup(&root, &["check"]);
    let shown = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{shown}{}", text(&out.stderr));
    assert_eq!(shown.matches("C50101").count(), 1, "{shown}");
    assert!(shown.contains("ch0.c"), "the first path: {shown}");
    assert!(shown.contains("and 7 more instances"), "{shown}");
    assert!(!shown.contains("ch1.c"), "{shown}");

    let json = cup(&root, &["check", "--format", "json"]);
    let lines = text(&json.stdout);
    let records = lines.lines().filter(|l| l.contains("C50101")).count();
    assert_eq!(records, 8, "{lines}");
}

#[test]
fn a_single_instance_prints_no_count() {
    let root = workspace("one", &board(OPEN_PIN, 1), "");
    let out = text(&cup(&root, &["check"]).stdout);
    assert!(out.contains("C50101") && out.contains("ch0.c"), "{out}");
    assert!(!out.contains("more instance"), "{out}");
}

#[test]
fn a_waiver_counts_once_for_each_instance() {
    let root = workspace("w8", &board(WAIVED, 8), "[policy]\nwaivers = 7\n");
    let out = cup(&root, &["check"]);
    let shown = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{shown}{}", text(&out.stderr));
    assert!(shown.contains("R26344"), "{shown}");
    assert!(shown.contains("8 counted waivers"), "{shown}");
}

#[test]
fn a_ceiling_of_eight_admits_eight_instance_waivers() {
    let root = workspace("w8ok", &board(WAIVED, 8), "[policy]\nwaivers = 8\n");
    let out = cup(&root, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}{}",
        text(&out.stdout),
        text(&out.stderr)
    );
}

/// A module whose port states bands beside the transient record.
const BANDED: &str = "port din: Signal.in { transient: none(because: \"fixture\"), i: 0mA..=5mA }\n  part c: fx_in;\n  net d_in: push_pull { din.sig, c.i }";

/// The module states what it proves, over a record.
const PROVING: &str = "part c: fx_in;\n  unused { c.i }: nc;";

/// The stderr of `cup check` over `board`, with the exit code asserted to be 0.
fn stderr_of_clean_run(name: &str, board: &str) -> String {
    let root = workspace(name, board, "");
    let out = cup(&root, &["check"]);
    let err = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{}{err}", text(&out.stdout));
    err
}

#[test]
fn port_bands_named_once_per_module() {
    let text = board(BANDED, 3).replace(
        "board t rev a {",
        "board t rev a {\n  part u1: fx_out;\n  net d: push_pull { u1.o, ch0.din.sig, ch1.din.sig, ch2.din.sig }",
    );
    let text = text.replace("use lib.fx.fx_in;", "use lib.fx.fx_in;\nuse lib.fx.fx_out;");
    let err = stderr_of_clean_run("bands", &text);
    assert_eq!(err.matches("port_bands:chan").count(), 1, "{err}");
}

#[test]
fn proves_is_read() {
    let text = board(PROVING, 1).replace(
        "module chan() {",
        "module chan() proves [v_in_ok] over { v: 0V..=5V } {",
    );
    let err = stderr_of_clean_run("proves", &text);
    assert_eq!(err.matches("proves:chan").count(), 1, "{err}");
}

#[test]
fn module_placed_by_no_board_is_said() {
    let err = stderr_of_clean_run("unplaced", &board(PROVING, 0));
    let line = "chan: placed by no board, only its names and wires were checked";
    assert_eq!(err.matches(line).count(), 1, "{err}");
}
