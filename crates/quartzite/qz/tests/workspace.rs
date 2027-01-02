//! Slice 3 rows 115 to 123 and 137: `qz::find_root`, `qz::load_workspace`, `qz::select_program`
//! on a scratch copy of `examples/blinky` (ticket ~MFY2HXT, WP-W). An edit of plan section 3.3 is
//! a string replacement this file applies to the copy; nothing under `conformance/` is written.
//!
//! Spec: lithos 10.1 Global flags (the root; N14-L424 no workspace), Exit codes and machine
//! output (spans of findings outside a source file, N14-L332, N14-L419), Per-compiler surface
//! (N14-L418: a carry at the 2.4 path under `derived/`, else `R26003 subject_unresolved` at the
//! `use` line), Determinism rule (no absolute path, `/` separators); lithos 10.2 (`[workspace]`,
//! `[dependencies]`, Member source set N14-L420); quartzite 16.1b (fact order, N14-Q263);
//! the slice 3 plan sections 3.2, 3.3 (E2, E4, E5, E14), 4 (F2).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use quartzite_corpus::{self as corpus, CaseKind};
use qz::{LoadFailure, Selected, find_root, load_workspace, select_program};
use regolith_diag::{Diagnostic, Registry, render_json, render_text};

const CARRY: &str = "derived/cuprite/sensor_board@b.board_netlist.lart";

// ---------------------------------------------------------------------------------------------
// The scratch workspace.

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
        "qz_ws_{name}_{}_{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    remove_tree(&dir);
    copy_dir(&example(), &dir);
    put_netlist(&dir);
    dir
}

/// Replaces `old` (which must occur) by `new` in the workspace file `rel`.
fn edit(root: &Path, rel: &str, old: &str, new: &str) {
    let p = root.join(rel);
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert!(s.contains(old), "{rel}: no `{old}` to replace");
    std::fs::write(&p, s.replacen(old, new, 1)).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
}

fn remove(root: &Path, rel: &str) {
    let p = root.join(rel);
    std::fs::remove_file(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
}

/// The 1-based line and column of the first `needle` in the workspace file `rel`.
fn position(root: &Path, rel: &str, needle: &str) -> (u64, u64) {
    let s = std::fs::read_to_string(root.join(rel)).expect("readable");
    for (k, l) in s.lines().enumerate() {
        if let Some(c) = l.find(needle) {
            return ((k + 1) as u64, (c + 1) as u64);
        }
    }
    panic!("{rel}: no `{needle}`")
}

fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

// ---------------------------------------------------------------------------------------------
// Failures.

/// Loads and selects; the failure of whichever step refused.
fn load_select(root: &Path, variant: Option<&str>) -> Result<(), LoadFailure> {
    let l = load_workspace(root)?;
    select_program(&l, variant).map(|_| ())
}

fn user(r: Result<(), LoadFailure>, what: &str) -> Vec<Diagnostic> {
    match r {
        Err(LoadFailure::User(ds)) => {
            assert!(!ds.is_empty(), "{what}: User with no diagnostic");
            ds
        }
        other => panic!("{what}: want LoadFailure::User, got {other:?}"),
    }
}

fn one(ds: Vec<Diagnostic>, code: &str, what: &str) -> Diagnostic {
    let codes: Vec<String> = ds.iter().map(|d| d.code().to_string()).collect();
    assert_eq!(codes, [code], "{what}: one {code} and no second (D2)");
    ds.into_iter().next().expect("one")
}

fn text(d: &Diagnostic) -> String {
    render_text(d, Registry::builtin()).unwrap_or_else(|e| panic!("{e}"))
}

/// Whether the JSON object of the diagnostic has `span: null`.
fn span_null(d: &Diagnostic) -> bool {
    render_json(d, Registry::builtin()).unwrap_or_else(|e| panic!("{e}"))["span"].is_null()
}

/// `(file, line, col)` of the diagnostic's span; panics on `span: null`.
fn at(d: &Diagnostic) -> (String, u64, u64) {
    let j = render_json(d, Registry::builtin()).unwrap_or_else(|e| panic!("{e}"));
    let s = &j["span"];
    assert!(!s.is_null(), "{}: span is null", text(d));
    (
        s["file"].as_str().expect("file").to_owned(),
        s["line"].as_u64().expect("line"),
        s["col"].as_u64().expect("col"),
    )
}

fn assert_relative(path: &str, what: &str) {
    assert!(!path.contains('\\'), "{what}: `{path}` holds a backslash");
    assert!(!path.starts_with('/'), "{what}: `{path}` is absolute");
    assert!(
        !path.contains(':'),
        "{what}: `{path}` holds a drive or a scheme"
    );
    assert!(
        !path.split('/').any(|c| c == ".." || c == "."),
        "{what}: `{path}` is not normal"
    );
}

// ---------------------------------------------------------------------------------------------
// Rows.

/// Row 115: the root is the nearest of the start and its ancestors whose `lithos.toml` holds
/// `[workspace]`; a member's or a package's `lithos.toml` (no `[workspace]`) is passed over.
#[test]
fn the_root_is_the_nearest_ancestor_with_a_workspace_table() {
    let ws = scratch("root");
    for start in [
        "",
        "blinky",
        "blinky/tests",
        "pkgs/lib.st",
        "derived/cuprite",
        "board",
    ] {
        let got =
            find_root(&ws.join(start)).unwrap_or_else(|f| panic!("find_root({start:?}): {f:?}"));
        assert_eq!(canon(&got), canon(&ws), "find_root from `{start}`");
    }
    let inner = ws.join("blinky/tests/inner");
    std::fs::create_dir_all(inner.join("deep")).expect("mkdir");
    std::fs::write(
        inner.join("lithos.toml"),
        "edition = \"0.1\"\n\n[workspace]\nmembers = []\n",
    )
    .expect("write");
    let got = find_root(&inner.join("deep")).unwrap_or_else(|f| panic!("{f:?}"));
    assert_eq!(canon(&got), canon(&inner), "the nearest workspace wins");
}

/// Row 116: no `[workspace]` in or above the start is one `M00125 project_invalid`, `span:
/// null`, naming `lithos.toml` and `[workspace]` (N14-L424).
#[test]
fn no_workspace_above_is_refused_as_h9_decides() {
    let bare = std::env::temp_dir().join(format!("qz_ws_bare_{}", std::process::id()));
    remove_tree(&bare);
    std::fs::create_dir_all(bare.join("member")).expect("mkdir");
    std::fs::write(
        bare.join("member/lithos.toml"),
        "[package]\nname = \"m\"\nversion = \"0.1.0\"\nproducts = [\"quartzite\"]\n",
    )
    .expect("write");
    for start in [bare.clone(), bare.join("member")] {
        let what = format!("find_root({})", start.display());
        let d = one(user(find_root(&start).map(|_| ()), &what), "M00125", &what);
        assert!(span_null(&d), "{what}: span is null");
        let t = text(&d);
        assert!(t.starts_with("M00125 project_invalid: "), "{what}: {t}");
        assert!(
            t.contains("lithos.toml") && t.contains("[workspace]"),
            "{what}: {t}"
        );
        assert!(
            !t.contains(&*bare.to_string_lossy()),
            "{what}: an absolute path printed: {t}"
        );
    }
}

/// Row 117 (N14-L432): a member without a `lithos.toml` is read with its name, products and
/// version inferred, and selects the same program.
#[test]
fn a_member_without_a_manifest_is_inferred() {
    let ws = scratch("inferred");
    let loaded = load_workspace(&ws).expect("loads");
    let got: Selected<'_> = select_program(&loaded, None).expect("selects");
    assert_eq!(got.program.as_str(), "blinky");
    let sources: Vec<&str> = got.sources.iter().map(|f| f.path).collect();
    assert_eq!(
        sources,
        ["blinky/blinky.qz", "blinky/tests/blink_toggles.qz"]
    );
}

/// A written member `[package]` still wins over the inferred values.
#[test]
fn a_written_member_manifest_wins() {
    let ws = scratch("written");
    std::fs::write(
        ws.join("blinky/lithos.toml"),
        "[package]\nname = \"other\"\nversion = \"2.0.0\"\nproducts = [\"quartzite\"]\n",
    )
    .expect("write");
    let loaded = load_workspace(&ws).expect("loads");
    let got = select_program(&loaded, None).expect("selects");
    assert_eq!(got.program.as_str(), "other");
}

/// N14-L433: a `members` entry that names no directory, and N14-L432: a directory name that is
/// no package name with no `[package]` to say otherwise, are `M00125 project_invalid` at the
/// entry.
#[test]
fn a_member_that_cannot_be_inferred_is_m00125_at_its_entry() {
    for (dir, rename, needle) in [
        ("blnky", false, "no directory"),
        ("Blink-App", true, "not a package name"),
    ] {
        let ws = scratch("cannot");
        if rename {
            std::fs::rename(ws.join("blinky"), ws.join(dir)).expect("rename");
        }
        edit(&ws, "lithos.toml", "\"blinky\"]", &format!("\"{dir}\"]"));
        let d = one(user(load_select(&ws, None), dir), "M00125", dir);
        let (file, line, col) = at(&d);
        let (want_line, quote) = position(&ws, "lithos.toml", &format!("\"{dir}\""));
        assert_eq!(
            (file.as_str(), line),
            ("lithos.toml", want_line),
            "{}",
            text(&d)
        );
        assert!(col == quote || col == quote + 1, "{}", text(&d));
        assert!(text(&d).contains(needle), "{}", text(&d));
    }
}

/// N14-L433: a one-directory project. The root is the member, named after its directory, and its
/// source set passes over the dependency packages, `derived/` and dot directories.
#[test]
fn the_root_as_sole_member_is_a_one_directory_project() {
    let ws = scratch("flat");
    for f in ["blinky.qz", "tests/blink_toggles.qz"] {
        let dst = ws.join(f);
        std::fs::create_dir_all(dst.parent().expect("a parent")).expect("mkdir");
        std::fs::rename(ws.join("blinky").join(f), dst).expect("move");
    }
    std::fs::remove_dir_all(ws.join("blinky")).expect("rmdir");
    std::fs::remove_dir_all(ws.join("board")).expect("rmdir");
    std::fs::write(ws.join("pkgs/lib.st/stray.qz"), "stray").expect("write");
    std::fs::create_dir_all(ws.join(".wt/copy")).expect("mkdir");
    std::fs::write(ws.join(".wt/copy/stray.qz"), "stray").expect("write");
    edit(&ws, "lithos.toml", "[\"board\", \"blinky\"]", "[\".\"]");
    let loaded = load_workspace(&ws).expect("loads");
    let got = select_program(&loaded, None).expect("selects");
    let name = ws
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(got.program.as_str(), name.to_ascii_lowercase());
    let sources: Vec<&str> = got.sources.iter().map(|f| f.path).collect();
    assert_eq!(sources, ["blinky.qz", "tests/blink_toggles.qz"]);
}

/// N14-L434: a written tier other than the one the toolchain carries is `M00113
/// newer_release_needed` at the value; an absent one is the carried tier.
#[test]
fn a_wrong_tier_is_m00113_and_an_absent_one_is_accepted() {
    let ws = scratch("tier");
    edit(&ws, "lithos.toml", "version = \"0\"", "version = \"0.5\"");
    let d = one(user(load_select(&ws, None), "tier"), "M00113", "tier");
    let (line, col) = position(&ws, "lithos.toml", "\"0.5\"");
    assert_eq!(
        at(&d),
        ("lithos.toml".to_owned(), line, col),
        "{}",
        text(&d)
    );
    assert!(text(&d).contains("`0`"), "{}", text(&d));
    edit(&ws, "lithos.toml", "version = \"0.5\"\n", "");
    load_select(&ws, None).expect("loads");
}

/// Row 118 (E4): a `[dependencies]` path at no directory is one `M00117
/// package_unknown` at that entry, and no `M00101 lock_mismatch` (N14-L334).
#[test]
fn an_absent_path_package_is_m00117() {
    let ws = scratch("path");
    edit(
        &ws,
        "lithos.toml",
        "path = \"pkgs/lib.st\"",
        "path = \"pkgs/lib.nowhere\"",
    );
    let d = one(user(load_select(&ws, None), "E4"), "M00117", "E4");
    let (file, line, _) = at(&d);
    let (want_line, _) = position(&ws, "lithos.toml", "\"lib.st\"");
    assert_eq!(
        (file.as_str(), line),
        ("lithos.toml", want_line),
        "E4: {}",
        text(&d)
    );
    assert!(
        text(&d).contains("lib.st"),
        "E4 names the package: {}",
        text(&d)
    );
}

/// Row 119: the selection of the unedited example is the input of `e2e/blinky`: the program,
/// its sources (with `tests/`, N14-L420), the carry at its 2.4 path, the facts in the order of
/// `source.toml` (N14-Q263), bytes equal.
#[test]
fn the_blinky_selection_is_the_input_of_e2e_blinky() {
    let ws = scratch("select");
    let l = load_workspace(&ws).unwrap_or_else(|f| panic!("load_workspace: {f:?}"));
    let s: Selected<'_> = select_program(&l, None).unwrap_or_else(|f| panic!("select: {f:?}"));
    let case = corpus::find(CaseKind::E2eSource, "blinky").expect("e2e/blinky");
    let st = corpus::read_source(&case.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let read = |rel: &str| std::fs::read(corpus::repo_root().join(rel)).expect("readable");
    let base = |p: &str| p.rsplit('/').next().expect("a name").to_owned();

    assert_eq!(s.program.as_str(), st.program, "program");
    assert_eq!(s.stem, "@default", "stem (N14-L422)");

    let paths: Vec<&str> = s.sources.iter().map(|f| f.path).collect();
    assert_eq!(
        paths,
        ["blinky/blinky.qz", "blinky/tests/blink_toggles.qz"],
        "sources"
    );
    assert_eq!(st.sources.len(), 1);
    assert!(
        s.sources[0].bytes == read(&st.sources[0]).as_slice(),
        "blinky.qz bytes"
    );

    let carries: Vec<&str> = s.carries.iter().map(|f| f.path).collect();
    assert_eq!(
        carries,
        [CARRY],
        "the one carry, at the 2.4 path (N14-L418)"
    );
    assert!(
        s.carries[0].bytes == read(&st.carries[0]).as_slice(),
        "carry bytes"
    );

    let got: Vec<String> = s.facts.iter().map(|f| base(f.path)).collect();
    let want: Vec<String> = st.facts.iter().map(|p| base(p)).collect();
    assert_eq!(got, want, "fact names in the order of source.toml");
    for (f, p) in s.facts.iter().zip(&st.facts) {
        assert!(
            f.path.starts_with("pkgs/"),
            "{}: a fact of a path package",
            f.path
        );
        assert!(f.bytes == read(p).as_slice(), "{}: bytes equal {p}", f.path);
    }
}

/// Row 120 (E5): `qz build fast` names a variant the program does not declare: one `M00104
/// word_unknown`, `span: null`, naming it.
#[test]
fn an_undeclared_variant_is_m00104() {
    let ws = scratch("variant");
    let l = load_workspace(&ws).unwrap_or_else(|f| panic!("load_workspace: {f:?}"));
    let d = one(
        user(select_program(&l, Some("fast")).map(|_| ()), "E5"),
        "M00104",
        "E5",
    );
    assert!(span_null(&d), "E5: span is null");
    assert!(
        text(&d).contains("fast"),
        "E5 names the variant: {}",
        text(&d)
    );
}

/// Row 121 (E14): with the committed carry removed, every diagnostic is `R26003
/// subject_unresolved` at a `use` line, one of them in `blinky/blinky.qz`, the message printing
/// the committed path read (N14-L418); never `M00126 run_cache_absent_or_old`.
#[test]
fn a_missing_board_carry_is_refused_as_h1_decides() {
    let ws = scratch("carry");
    remove(&ws, CARRY);
    let ds = user(load_select(&ws, None), "E14");
    let (use_line, _) = position(&ws, "blinky/blinky.qz", "use cuprite:");
    let mut in_program = false;
    for d in &ds {
        assert_eq!(d.code().to_string(), "R26003", "E14: {}", text(d));
        let (file, line, _) = at(d);
        let (want, _) = position(&ws, &file, "use cuprite:");
        assert_eq!(line, want, "E14: the `use` line of {file}: {}", text(d));
        assert!(
            text(d).contains(CARRY),
            "E14 prints the path read: {}",
            text(d)
        );
        in_program |= file == "blinky/blinky.qz" && line == use_line;
    }
    assert!(
        in_program,
        "E14: no R26003 at the `use` of blinky/blinky.qz"
    );
    assert!(
        ds.len() <= 2,
        "E14: one per file that uses the carry, got {}",
        ds.len()
    );
}

/// Lithos 3.6 Imports (~B73TDAH): a `use` that names no package, module or item is taken on
/// trust by nothing. Each line is `R26003 subject_unresolved` at the part that does not exist,
/// and the message says which part.
#[test]
fn a_use_line_that_names_nothing_is_refused() {
    for (line, part) in [
        ("use std.nonsense.{foo};", "nonsense"),
        ("use nowhere.lib.{foo};", "nowhere"),
        ("use std.control.{pidd};", "pidd"),
        ("use std.control.*;", "*"),
    ] {
        let ws = scratch("use_nothing");
        edit(
            &ws,
            "blinky/blinky.qz",
            "use cuprite:",
            &format!("{line}\nuse cuprite:"),
        );
        let d = one(user(load_select(&ws, None), line), "R26003", line);
        let (file, l, c) = at(&d);
        let (want_line, want_col) = position(&ws, "blinky/blinky.qz", line);
        let offset = line.find(part).expect("the part is in the line") as u64;
        assert_eq!(file, "blinky/blinky.qz", "{line}: the file");
        assert_eq!(l, want_line, "{line}: the line of the `use`");
        assert_eq!(c, want_col + offset, "{line}: at `{part}`: {}", text(&d));
        assert!(
            text(&d).contains(part),
            "{line}: names `{part}`: {}",
            text(&d)
        );
    }
}

/// `use std.control.{pid, svm};` names std functions that exist: nothing is refused.
#[test]
fn a_use_line_that_names_a_std_item_passes() {
    let ws = scratch("use_std");
    edit(
        &ws,
        "blinky/blinky.qz",
        "use cuprite:",
        "use std.control.{pid, svm};\nuse cuprite:",
    );
    load_select(&ws, None).unwrap_or_else(|f| panic!("a std `use` is refused: {f:?}"));
}

/// Row 122: every path a selection or a finding holds is workspace-relative with `/` separators
/// and names a file of the workspace (Determinism rule; this host is Windows).
#[test]
fn every_path_is_workspace_relative_with_forward_slashes() {
    let ws = scratch("paths");
    let l = load_workspace(&ws).unwrap_or_else(|f| panic!("load_workspace: {f:?}"));
    let s = select_program(&l, None).unwrap_or_else(|f| panic!("select: {f:?}"));
    for f in s.sources.iter().chain(&s.carries).chain(&s.facts) {
        assert_relative(f.path, "selection");
        assert!(
            ws.join(f.path).is_file(),
            "{}: no such file in the workspace",
            f.path
        );
    }
    let ws = scratch("paths_e2");
    edit(&ws, "lithos.toml", "\"blinky\"]", "\"blnky\"]");
    let ws_path = scratch("paths_e4");
    edit(
        &ws_path,
        "lithos.toml",
        "path = \"pkgs/lib.st\"",
        "path = \"pkgs/lib.nowhere\"",
    );
    let ws_carry = scratch("paths_e14");
    remove(&ws_carry, CARRY);
    for (root, what) in [(&ws, "E2"), (&ws_path, "E4"), (&ws_carry, "E14")] {
        for d in user(load_select(root, None), what) {
            let (file, _, _) = at(&d);
            assert_relative(&file, what);
            let t = text(&d);
            assert!(!t.contains('\\'), "{what}: a backslash printed: {t}");
            assert!(
                !t.contains(&*root.to_string_lossy()),
                "{what}: the root printed: {t}"
            );
        }
    }
}

/// Row 123: a key of the 10.2 grammar the slice does not read is `LoadFailure::Unsupported`
/// naming it (rule 1 of slice 2 section 4: refuse, never skip).
#[test]
fn a_manifest_key_the_slice_does_not_read_is_unsupported_naming_it() {
    let cases: [(&str, &str, &str); 2] = [
        (
            "members = [\"board\", \"blinky\"]",
            "members = [\"board\", \"blinky\"]\nstores = { lab = \"file:///srv/lab\" }\nledger_store = \"lab\"",
            "stores",
        ),
        (
            "lithos = \"0.1.0\"",
            "lithos = \"0.1.0\"\ncc = { name = \"arm-none-eabi-gcc\", version = \"13.2.1\", flags = [], sha256 = { \"x86_64-linux\" = \"sha256:00\" } }",
            "cc",
        ),
    ];
    for (old, new, name) in cases {
        let ws = scratch("unread");
        edit(&ws, "lithos.toml", old, new);
        match load_select(&ws, None) {
            Err(LoadFailure::Unsupported(s)) => {
                assert!(s.contains(name), "`{name}`: `{s}` does not name it");
            }
            other => panic!("`{name}`: want Unsupported naming it, got {other:?}"),
        }
    }
}

/// 10.2: operator and lab keys, `[sim]`, `[policy]` and another product's table are read (or are
/// not `qz`'s) and do not stop the load (decision N14-L438).
#[test]
fn keys_and_tables_that_decide_nothing_for_qz_are_accepted() {
    let ws = scratch("accepted");
    edit(
        &ws,
        "lithos.toml",
        "members = [\"board\", \"blinky\"]",
        "members = [\"board\", \"blinky\"]\noperators = { ana = \"ed25519:MCowBQYDK2VwAyEA\" }\n\
         labs = { tl = { key = \"ed25519:MCowBQYDK2VwAyEA\" } }",
    );
    edit(
        &ws,
        "lithos.toml",
        "[quartzite]",
        "[sim]\nbackends = [\"host\"]\n\n[cuprite]\nversion = \"0\"\n\n[quartzite]",
    );
    if let Err(e) = load_select(&ws, None) {
        panic!("{e:?}");
    }
}

/// Row 137 (F2): the fact files of the example's path packages equal the conformance fixtures
/// `e2e/blinky` names, byte for byte; each fact file is found once.
#[test]
fn the_example_packages_equal_the_conformance_fixtures() {
    let case = corpus::find(CaseKind::E2eSource, "blinky").expect("e2e/blinky");
    let st = corpus::read_source(&case.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let root = corpus::repo_root();
    let read = |p: &Path| std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let pkgs = example().join("pkgs");
    let mut found = Vec::new();
    for e in std::fs::read_dir(&pkgs).expect("pkgs") {
        let dir = e.expect("an entry").path();
        for f in std::fs::read_dir(&dir).expect("a package") {
            found.push(f.expect("an entry").path());
        }
    }
    for fact in &st.facts {
        let name = fact.rsplit('/').next().expect("a name");
        let hits: Vec<&PathBuf> = found
            .iter()
            .filter(|p| p.file_name().is_some_and(|n| n == name))
            .collect();
        assert_eq!(
            hits.len(),
            1,
            "{name}: found {hits:?} under examples/blinky/pkgs"
        );
        assert!(
            read(hits[0]) == read(&root.join(fact)),
            "{name}: bytes differ from {fact}"
        );
    }
}
