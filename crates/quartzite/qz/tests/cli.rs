// frob:accept SYS013 because="the test forms the netlist with cuprite-board as the board compiler does and hands it to qz as a file; qz carries no library edge to cuprite outside tests; drop when the carry flow is declared"
//! Slice 3 rows 128 to 136, 138, 139: the `qz` binary, end to end, on a scratch copy of
//! `examples/blinky` (ticket ~DAKZGAD, WP-Q3). An edit of plan section 3.3 is a string
//! replacement this file applies to the copy; nothing under `conformance/` is written.
//!
//! Spec: lithos 10.1 (Global flags, Exit codes and machine output, Outcomes without a code
//! N14-L423, N14-L426, N14-L427, The records protocol: `check` writes nothing, a failed build
//! writes nothing, Per-compiler surface N14-L418, N14-L422, Determinism rule), 10.2 Member source
//! set (N14-L420); the slice 3 plan sections 3.3 (E1 to E15, D1 to D5, as amended by
//! `docs/spec_review/HTW1NZ4/ROWS.md` section 3: E10 deletes the `tick:` entry, E14 is `R26003
//! subject_unresolved`), 3.4, 3.5.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use cuprite_board::compile_board;
use cuprite_front::Source;
use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_front::File;
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use qz::{ProgramInput, artifacts, build_program};
use regolith_diag::Symbol;

const CARRY: &str = "derived/cuprite/sensor_board@b.board_netlist.lart";
const OUT: &str = "derived/quartzite/blinky";
const SRC: &str = "blinky/blinky.qz";

// ---------------------------------------------------------------------------------------------
// The scratch workspace and the binary.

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

fn example() -> PathBuf {
    corpus::repo_root().join("examples/blinky")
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
    let dir = std::env::temp_dir().join(format!(
        "qz_cli_{name}_{}_{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    remove_tree(&dir);
    copy_dir(&example(), &dir);
    put_netlist(&dir);
    dir
}

/// Every file under `root`, by `/`-separated relative path, with its bytes.
fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).expect("a directory") {
            let p = e.expect("an entry").path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .expect("under the root")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&p).expect("readable"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

struct Run {
    stdout: String,
    stderr: String,
    exit: i32,
}

impl std::fmt::Debug for Run {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "exit {}\n--- stdout\n{}--- stderr\n{}",
            self.exit, self.stdout, self.stderr
        )
    }
}

/// Runs the `qz` binary in `cwd`.
fn qz(cwd: &Path, args: &[&str]) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_qz"))
        .args(args)
        .current_dir(cwd)
        .env_remove("QZ_TEST_INJECT")
        .output()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    Run {
        stdout: String::from_utf8(o.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(o.stderr).expect("stderr is UTF-8"),
        exit: o.status.code().expect("an exit code"),
    }
}

fn read_text(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The 1-based line of the first `needle` in the workspace file `rel`.
fn line_of(root: &Path, rel: &str, needle: &str) -> u64 {
    let s = read_text(root, rel);
    for (k, l) in s.lines().enumerate() {
        if l.contains(needle) {
            return (k + 1) as u64;
        }
    }
    panic!("{rel}: no `{needle}`")
}

/// The diagnostic objects of a JSON stream (every line but the summary).
fn json_diags(r: &Run) -> Vec<serde_json::Value> {
    let lines: Vec<serde_json::Value> = r
        .stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("`{l}`: {e}; {r:?}")))
        .collect();
    let (last, diags) = lines
        .split_last()
        .unwrap_or_else(|| panic!("no line: {r:?}"));
    assert_eq!(last["summary"], true, "the last line is the summary: {r:?}");
    assert_eq!(
        last["exit"].as_i64(),
        Some(i64::from(r.exit)),
        "summary exit: {r:?}"
    );
    diags.to_vec()
}

fn refs(v: &[(String, Vec<u8>)]) -> Vec<File<'_>> {
    v.iter().map(|(p, b)| File { path: p, bytes: b }).collect()
}

// ---------------------------------------------------------------------------------------------
// The first errors of plan section 3.3.

/// One edit: the file, the replaced text and its replacement (`None` removes the file).
struct Edit {
    id: &'static str,
    file: &'static str,
    old: &'static str,
    new: Option<&'static str>,
    /// The code every diagnostic carries.
    code: &'static str,
    /// Where the diagnostic is: file and a needle on its line (`None`: `span: null`, or any line
    /// of that file).
    at: Option<(&'static str, Option<&'static str>)>,
    /// Extra arguments after the verb.
    variant: Option<&'static str>,
}

#[allow(clippy::too_many_lines)] // one row per first error
fn first_errors() -> Vec<Edit> {
    let e = |id, file, old, new, code, at| Edit {
        id,
        file,
        old,
        new,
        code,
        at,
        variant: None,
    };
    vec![
        e(
            "E1",
            "lithos.toml",
            "edition = \"0.1\"\n",
            Some(""),
            "M00125",
            Some(("lithos.toml", None)),
        ),
        e(
            "E2",
            "lithos.toml",
            "\"blinky\"]",
            Some("\"blnky\"]"),
            "M00125",
            Some(("lithos.toml", Some("\"blnky\""))),
        ),
        e(
            "E3",
            "lithos.toml",
            "members = ",
            Some("member = "),
            "M00104",
            Some(("lithos.toml", Some("member = "))),
        ),
        e(
            "E4",
            "lithos.toml",
            "path = \"pkgs/lib.st\"",
            Some("path = \"pkgs/lib.nowhere\""),
            "M00117",
            Some(("lithos.toml", Some("lib.nowhere"))),
        ),
        Edit {
            id: "E5",
            file: "lithos.toml",
            old: "",
            new: Some(""),
            code: "M00104",
            at: None,
            variant: Some("fast"),
        },
        e(
            "E6",
            SRC,
            "static on: bool",
            Some("static on:\r bool"),
            "R10101",
            Some((SRC, Some("task blink("))),
        ),
        e(
            "E7",
            SRC,
            "led.set(on); }",
            Some("led.set(on) }"),
            "R10201",
            Some((SRC, Some("task blink("))),
        ),
        e(
            "E8",
            SRC,
            "tick: periodic(board.tim6, at: 1kHz),",
            Some("tick: board.tim6 at 1kHz periodic,"),
            "R10214",
            Some((SRC, Some("tick:"))),
        ),
        e(
            "E9",
            SRC,
            "run blink(board.led)",
            Some("run blink(board.lde)"),
            "R20201",
            Some((SRC, Some("run blink("))),
        ),
        e(
            "E10",
            SRC,
            "    tick: periodic(board.tim6, at: 1kHz),\n",
            Some(""),
            "Q34401",
            Some((SRC, None)),
        ),
        e(
            "E11",
            SRC,
            "led.set(on); }",
            Some("board.led.set(on); }"),
            "Q34018",
            Some((SRC, Some("task blink("))),
        ),
        e(
            "E12",
            SRC,
            "{ leaf blink; }",
            Some("{ }"),
            "Q37210",
            Some((SRC, None)),
        ),
        e(
            "E13",
            CARRY,
            "type: push_pull",
            Some("type: push_pulx"),
            "R00800",
            Some((CARRY, None)),
        ),
        e(
            "E14",
            CARRY,
            "",
            None,
            "R26003",
            Some((SRC, Some("use cuprite:"))),
        ),
    ]
}

/// Whether a printed code matches the wanted one (`R00800` stands for any `R008xx` or `R26004
/// carry_hand_edited`, the codes `regolith-carry` gives, plan row E13).
fn code_matches(got: &str, want: &str) -> bool {
    if want == "R00800" {
        return got.starts_with("R008") || got == "R26004";
    }
    got == want
}

/// Applies the edit to the scratch copy; returns the bytes to restore (`D3`).
fn apply(ws: &Path, e: &Edit) -> Option<Vec<u8>> {
    let p = ws.join(e.file);
    let before = std::fs::read(&p).ok();
    match e.new {
        None => std::fs::remove_file(&p).unwrap_or_else(|x| panic!("{}: {x}", e.file)),
        Some(new) if !e.old.is_empty() => {
            let s = String::from_utf8(before.clone().expect("the file")).expect("UTF-8");
            assert!(s.contains(e.old), "{}: no `{}` in {}", e.id, e.old, e.file);
            std::fs::write(&p, s.replacen(e.old, new, 1)).expect("write");
        }
        Some(_) => {}
    }
    before
}

fn restore(ws: &Path, e: &Edit, before: Option<Vec<u8>>) {
    if let Some(b) = before {
        std::fs::write(ws.join(e.file), b).expect("write");
    }
}

fn args_of<'a>(e: &Edit, verb: &'a str, format: &'a str) -> Vec<&'a str> {
    let mut a = vec![verb];
    if let Some(v) = e.variant {
        a.push(v);
    }
    a.extend(["--format", format]);
    a
}

fn verb_of(e: &Edit) -> &'static str {
    if e.variant.is_some() {
        "build"
    } else {
        "check"
    }
}

/// Asserts D1, D2, D5 on the JSON stream of an edited run.
#[allow(clippy::many_single_char_names)]
fn assert_first_error(ws: &Path, e: &Edit, r: &Run) {
    let id = e.id;
    assert_eq!(r.exit, 1, "{id}: exit 1 (D5): {r:?}");
    let ds = json_diags(r);
    let max = if id == "E14" { 2 } else { 1 };
    assert!(
        !ds.is_empty() && ds.len() <= max,
        "{id}: one diagnostic and no cascade (D2), got {}: {r:?}",
        ds.len()
    );
    let mut on_line = false;
    for d in &ds {
        let code = d["code"].as_str().expect("code");
        assert!(
            code_matches(code, e.code),
            "{id}: code {code}, want {}: {r:?}",
            e.code
        );
        assert!(
            d["slug"].as_str().is_some_and(|s| !s.is_empty()),
            "{id}: slug"
        );
        match e.at {
            None => assert!(d["span"].is_null(), "{id}: span is null: {r:?}"),
            Some((file, needle)) => {
                let s = &d["span"];
                assert!(!s.is_null(), "{id}: a span (D1): {r:?}");
                let f = s["file"].as_str().expect("file");
                assert!(
                    !f.contains('\\') && !f.contains(':'),
                    "{id}: `{f}` is relative"
                );
                if id == "E14" && f != file {
                    continue;
                }
                assert_eq!(f, file, "{id}: span file: {r:?}");
                match needle {
                    Some(n) => {
                        on_line |= s["line"].as_u64() == Some(line_of(ws, file, n));
                    }
                    None => on_line = true,
                }
            }
        }
    }
    assert!(
        e.at.is_none() || on_line,
        "{id}: no diagnostic at the edited line: {r:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Rows.

/// Row 128: `qz build` on the example exits 0 and writes the ELF, the `LIR@1` text and the
/// annotation of N14-L422, equal to `artifacts` of `build_program` on `e2e/blinky`.
#[test]
fn qz_build_on_the_example_writes_the_image_of_row_49() {
    let ws = scratch("build");
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 0, "{r:?}");
    assert!(
        r.stdout.ends_with("build: 0 error, 0 report; exit 0\n"),
        "the text summary: {r:?}"
    );

    let case = corpus::find(CaseKind::E2eSource, "blinky").expect("e2e/blinky");
    let st = corpus::read_source(&case.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let read = |rel: &String| {
        (
            rel.clone(),
            std::fs::read(corpus::repo_root().join(rel)).expect("readable"),
        )
    };
    let (s, k, f): (Vec<_>, Vec<_>, Vec<_>) = (
        st.sources.iter().map(read).collect(),
        st.carries.iter().map(read).collect(),
        st.facts.iter().map(read).collect(),
    );
    let (sr, kr, fr) = (refs(&s), refs(&k), refs(&f));
    let program = Symbol::new(st.program.as_str());
    let built = build_program(
        &ProgramInput {
            program: &program,
            sources: &sr,
            carries: &kr,
            facts: &fr,
        },
        &native_thumb(),
        thumb(),
    )
    .unwrap_or_else(|e| panic!("build_program on e2e/blinky: {e}"));
    let want = artifacts(&built, &program, "@default");
    assert_eq!(want.len(), 3);
    // The image is equal byte for byte; the text files name the source by its path, which is
    // `blinky/blinky.qz` in the workspace and the corpus path in the case.
    for (rel, bytes) in &want {
        assert!(rel.starts_with(OUT), "{rel}");
        let got = std::fs::read(ws.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}; {r:?}"));
        if Path::new(rel).extension().is_some_and(|x| x == "elf") {
            assert!(
                got == *bytes,
                "{rel}: bytes differ from build_program on e2e/blinky"
            );
        } else {
            let want = String::from_utf8(bytes.clone())
                .expect("UTF-8")
                .replace(st.sources[0].as_str(), SRC);
            assert_eq!(
                String::from_utf8(got).expect("UTF-8"),
                want,
                "{rel}: differs from build_program on e2e/blinky, the source path aside"
            );
        }
    }
    let written: Vec<String> = tree(&ws)
        .into_keys()
        .filter(|p| p.starts_with("derived/quartzite/"))
        .collect();
    let mut names: Vec<String> = want.iter().map(|(p, _)| p.clone()).collect();
    names.sort();
    assert_eq!(written, names, "exactly the three files of N14-L422");
    // Row 114 at the command line: the unchecked block, with the tests not compiled named.
    assert!(
        r.stderr.contains("not a release input: ") && r.stderr.contains("checks not run"),
        "{r:?}"
    );
    for name in ["toolchain_pin", "test_items"] {
        assert!(r.stderr.lines().any(|l| l == name), "`{name}` named: {r:?}");
    }
}

/// Row 129: a second build writes equal bytes (LK7 at the command line).
#[test]
fn a_second_build_writes_equal_bytes() {
    let ws = scratch("twice");
    let one = qz(&ws, &["build"]);
    assert_eq!(one.exit, 0, "{one:?}");
    let first = tree(&ws);
    let two = qz(&ws, &["build"]);
    assert_eq!(two.exit, 0, "{two:?}");
    assert_eq!(one.stdout, two.stdout, "stdout");
    assert!(tree(&ws) == first, "the second build changed a byte");
    let other = scratch("twice_other");
    assert_eq!(qz(&other, &["build"]).exit, 0);
    let pick = |t: BTreeMap<String, Vec<u8>>| -> BTreeMap<String, Vec<u8>> {
        t.into_iter().filter(|(p, _)| p.starts_with(OUT)).collect()
    };
    assert!(
        pick(tree(&other)) == pick(first),
        "two workspaces at two paths build equal bytes"
    );
}

/// Fail closed: a clean build whose stderr block cannot be delivered must not exit 0 (10.1,
/// N14-L427: an output the host will not write is class 2).
#[test]
fn a_build_whose_stderr_cannot_be_written_exits_2_or_more() {
    use std::process::Stdio;
    let ws = scratch("stderr_closed");
    let mut child = Command::new(env!("CARGO_BIN_EXE_qz"))
        .arg("build")
        .current_dir(&ws)
        .env_remove("QZ_TEST_INJECT")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn qz: {e}"));
    // The read end goes away before the build ends, so the stderr write breaks.
    drop(child.stderr.take());
    let status = child.wait().expect("qz exits");
    let code = status.code().expect("an exit code");
    assert!(code >= 2, "a lost stderr write exited {code}");
}

/// Row 130: `qz check` on the example exits 0, prints one summary and writes no file.
#[test]
fn qz_check_on_the_example_exits_0_and_writes_no_file() {
    let ws = scratch("check");
    let before = tree(&ws);
    let r = qz(&ws, &["check"]);
    assert_eq!(r.exit, 0, "{r:?}");
    assert_eq!(r.stdout, "check: 0 error, 0 report; exit 0\n", "{r:?}");
    assert!(
        !r.stderr.contains("not a release input"),
        "no image, no block: {r:?}"
    );
    let j = qz(&ws, &["check", "--format", "json"]);
    assert_eq!(j.exit, 0, "{j:?}");
    assert!(json_diags(&j).is_empty(), "{j:?}");
    assert!(tree(&ws) == before, "`check` wrote a file");
}

/// Row 131 (E1 to E14; D1, D2, D5): each first error is one diagnostic with a registered code,
/// at the edited line, exit 1.
#[test]
fn each_first_error_is_one_diagnostic_at_the_edited_line() {
    for e in first_errors() {
        let ws = scratch(e.id);
        let _ = apply(&ws, &e);
        let r = qz(&ws, &args_of(&e, verb_of(&e), "json"));
        assert_first_error(&ws, &e, &r);
        let t = qz(&ws, &args_of(&e, verb_of(&e), "text"));
        assert_eq!(t.exit, 1, "{}: text exit: {t:?}", e.id);
        assert!(t.stderr.is_empty(), "{}: nothing on stderr: {t:?}", e.id);
    }
}

/// Row 132 (E1 to E14; D3): the stated change clears each first error: the run after it exits 0.
#[test]
fn the_stated_change_clears_each_first_error() {
    for e in first_errors() {
        let ws = scratch(e.id);
        let before = apply(&ws, &e);
        assert_eq!(
            qz(&ws, &args_of(&e, verb_of(&e), "json")).exit,
            1,
            "{}: refused first",
            e.id
        );
        restore(&ws, &e, before);
        let r = if e.variant.is_some() {
            qz(&ws, &["build"])
        } else {
            qz(&ws, &["check"])
        };
        assert_eq!(r.exit, 0, "{}: the change clears it: {r:?}", e.id);
    }
}

/// Row 133 (E15): a form the toolchain does not build exits 3, prints no diagnostic, and names
/// the form at its file, line and column on stderr (N14-L426), as a plain refusal (N14-L429).
#[test]
fn an_unsupported_form_exits_3_naming_the_form_and_its_line() {
    let ws = scratch("e15");
    let e = Edit {
        id: "E15",
        file: SRC,
        old: "led.set(on); }",
        new: Some("while on { led.set(on); } }"),
        code: "",
        at: None,
        variant: None,
    };
    let _ = apply(&ws, &e);
    let line = line_of(&ws, SRC, "task blink(");
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb, "--format", "json"]);
        assert_eq!(r.exit, 3, "{verb}: {r:?}");
        assert!(
            json_diags(&r).is_empty(),
            "{verb}: no diagnostic object (N14-L426): {r:?}"
        );
        let first = r.stderr.lines().next().unwrap_or("");
        let place = format!("qz: not built: {SRC}:{line}:");
        assert!(first.starts_with(&place), "{verb}: `{place}` first: {r:?}");
        assert!(first.contains("while"), "{verb}: the form is named: {r:?}");
        assert!(
            r.stderr.contains("the workspace may be valid as written"),
            "{verb}: the note: {r:?}"
        );
        assert!(!r.stderr.contains("panicked"), "{verb}: {r:?}");
    }
    assert!(!ws.join(OUT).exists(), "a refused build wrote");
}

/// Row 134: a refused build writes nothing and leaves the earlier image whole.
#[test]
fn a_refused_build_writes_nothing_and_leaves_the_earlier_image() {
    let ws = scratch("refused");
    assert_eq!(qz(&ws, &["build"]).exit, 0);
    let before = tree(&ws);
    let e = &first_errors()[8]; // E9
    assert_eq!(e.id, "E9");
    let _ = apply(&ws, e);
    let r = qz(&ws, &["build"]);
    assert_eq!(r.exit, 1, "{r:?}");
    assert!(!r.stderr.contains("not a release input"), "{r:?}");
    let after = tree(&ws);
    for (p, b) in &before {
        if p == SRC {
            continue;
        }
        assert!(after.get(p) == Some(b), "{p} changed");
    }
    assert_eq!(before.len(), after.len(), "a file was added or removed");
}

/// Row 135 (D4): the text and the JSON form report the same diagnostics.
#[test]
fn text_and_json_report_the_same_diagnostics() {
    for e in first_errors() {
        let ws = scratch(e.id);
        let _ = apply(&ws, &e);
        let j = qz(&ws, &args_of(&e, verb_of(&e), "json"));
        let t = qz(&ws, &args_of(&e, verb_of(&e), "text"));
        assert_eq!(j.exit, t.exit, "{}: exit", e.id);
        let heads: Vec<String> = json_diags(&j)
            .iter()
            .map(|d| {
                format!(
                    "{} {}",
                    d["code"].as_str().unwrap(),
                    d["slug"].as_str().unwrap()
                )
            })
            .collect();
        let text_heads: Vec<&str> = t
            .stdout
            .lines()
            .filter(|l| heads.iter().any(|h| l.starts_with(&format!("{h}:"))))
            .collect();
        assert_eq!(
            text_heads.len(),
            heads.len(),
            "{}: each JSON diagnostic heads a text one: {t:?} {j:?}",
            e.id
        );
        let summary = t.stdout.lines().last().unwrap_or("");
        assert!(
            summary.contains(&format!("{} error", heads.len())),
            "{}: text summary counts: {t:?}",
            e.id
        );
    }
}

/// Row 136: `qz --version` prints `qz <version> build=none` and exits 0 (N14-L425).
#[test]
fn version_prints_the_form_h10_decides() {
    let ws = scratch("version");
    let r = qz(&ws, &["--version"]);
    assert_eq!(r.exit, 0, "{r:?}");
    assert_eq!(
        r.stdout,
        format!("qz {} build=none\n", env!("CARGO_PKG_VERSION"))
    );
    let bare = std::env::temp_dir();
    assert_eq!(qz(&bare, &["--version"]).exit, 0, "no workspace needed");
}

/// Row 138: no stdout byte holds an absolute path, a backslash or a date (Determinism rule).
#[test]
fn no_stdout_byte_holds_an_absolute_path_a_backslash_or_a_date() {
    let ws = scratch("determinism");
    let root = ws.to_string_lossy().into_owned();
    let mut runs = vec![
        qz(&ws, &["build"]),
        qz(&ws, &["build", "--format", "json"]),
        qz(&ws, &["check", "--format", "json"]),
    ];
    for e in first_errors() {
        let w = scratch(e.id);
        let _ = apply(&w, &e);
        runs.push(qz(&w, &args_of(&e, verb_of(&e), "text")));
        runs.push(qz(&w, &args_of(&e, verb_of(&e), "json")));
    }
    for r in &runs {
        // A JSON string escapes `"` as `\"`; any other backslash is a path separator.
        let bare = r.stdout.replace("\\\"", "");
        assert!(!bare.contains('\\'), "a backslash: {r:?}");
        assert!(!r.stdout.contains(&root), "the root: {r:?}");
        assert!(
            !r.stdout.contains(":\\") && !r.stdout.contains(":/"),
            "a drive: {r:?}"
        );
        let b = r.stdout.as_bytes();
        let date = b.windows(10).any(|w| {
            w[..4].iter().all(u8::is_ascii_digit)
                && w[4] == b'-'
                && w[5..7].iter().all(u8::is_ascii_digit)
                && w[7] == b'-'
                && w[8..].iter().all(u8::is_ascii_digit)
        });
        assert!(!date, "a date: {r:?}");
    }
}

/// Row 139: a build from a member directory and a build with `--workspace` find the same root
/// and write the same bytes.
#[test]
fn a_build_from_a_member_directory_and_with_workspace_find_the_same_root() {
    let a = scratch("from_member");
    let ra = qz(&a.join("blinky/tests"), &["build"]);
    assert_eq!(ra.exit, 0, "{ra:?}");
    let b = scratch("with_workspace");
    let rb = qz(
        &std::env::temp_dir(),
        &["build", "--workspace", &b.to_string_lossy()],
    );
    assert_eq!(rb.exit, 0, "{rb:?}");
    assert_eq!(ra.stdout, rb.stdout, "stdout");
    let pick = |t: BTreeMap<String, Vec<u8>>| -> BTreeMap<String, Vec<u8>> {
        t.into_iter().filter(|(p, _)| p.starts_with(OUT)).collect()
    };
    let (ta, tb) = (pick(tree(&a)), pick(tree(&b)));
    assert_eq!(ta.len(), 3, "three files under {OUT}");
    assert!(ta == tb, "the same bytes");
    assert!(
        !a.join("blinky/tests/derived").exists(),
        "written at the root"
    );
}

// frob:accept SYS013 because="the test forms the netlist with cuprite-board as the board compiler does and hands it to qz as a file; qz carries no library edge to cuprite outside tests; drop when the carry flow is declared"
/// cuprite 7.12: the netlist `cuprite-board` forms from the example's board is what `qz check`
/// and `qz build` read, from the run cache `cup check` publishes to; no netlist is authored.
#[test]
fn the_netlist_formed_from_the_board_is_what_a_build_reads() {
    let ws = scratch("chain");
    std::fs::remove_dir_all(ws.join("derived/cuprite")).expect("no committed netlist");
    let read =
        |rel: &str| std::fs::read_to_string(ws.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let texts: Vec<(String, String)> = std::fs::read_dir(ws.join("pkgs"))
        .expect("pkgs")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| ws.join("pkgs").join(n).join("facets.cupp").is_file())
        .map(|n| (n.clone(), read(&format!("pkgs/{n}/facets.cupp"))))
        .collect();
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, text)| (n.as_str(), Source { path: n, text }))
        .collect();
    let board = read("board/sensor_board.cup");
    let source = Source {
        path: "board/sensor_board.cup",
        text: &board,
    };
    let c = compile_board(source, &packages).expect("the board compiles");
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::write(
        run.join("sensor_board@b.board_netlist.lart"),
        regolith_carry::print(&c.carry),
    )
    .expect("write");
    for verb in ["check", "build"] {
        let r = qz(&ws, &[verb]);
        assert_eq!(r.exit, 0, "{verb}: {r:?}");
    }
}
