//! `lithos-cli::cli_args` (ticket LC2): the command line of lithos 10.1 and what a workspace-less
//! or unbuilt run says.
//!
//! Spec: lithos 10.1 Conventions (Global flags: `--format`, `--workspace`, `--version` with
//! `build=none`; decisions N14-L421 `M00104 argument_unresolved` with `span: null`, N14-L424
//! `M00125 manifest_incomplete` without a workspace) and Outcomes without a code (N14-L423 a form
//! not built is `lithos: not built: <text>`, class 3, never silent, never exit 0).

use std::path::Path;

use lithos_cli::{Command, Format, Rendered, parse_args, run};

fn argv(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_owned).collect()
}

fn parsed(s: &str) -> lithos_cli::Args {
    parse_args(&argv(s))
        .unwrap_or_else(|d| panic!("`lithos {s}`: refused: {} diagnostics", d.len()))
}

/// The one diagnostic code of a refused command line.
fn refused(s: &str) -> String {
    match parse_args(&argv(s)) {
        Err(ds) => {
            assert_eq!(ds.len(), 1, "`lithos {s}`: one diagnostic");
            ds[0].code().to_string()
        }
        Ok(_) => panic!("`lithos {s}` parsed; it must be refused"),
    }
}

fn run_in(s: &str, dir: &Path) -> Rendered {
    run(&argv(s), dir)
}

fn workspace(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("lithos_cli_args_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    std::fs::write(
        d.join("lithos.toml"),
        "edition = \"2026\"\n[workspace]\nmembers = []\n",
    )
    .expect("manifest");
    d
}

fn bare_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("lithos_cli_bare_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

#[test]
fn the_grammar_parses_global_flags_in_any_position() {
    let a = parsed("check");
    assert_eq!(a.format, Format::Text);
    assert_eq!(a.workspace, None);
    let a = parsed("--format json --workspace ws check --ladder");
    assert_eq!(a.format, Format::Json);
    assert_eq!(a.workspace.as_deref(), Some("ws"));
    let b = parsed("check --ladder --format json --workspace ws");
    assert_eq!(a.format, b.format);
    assert!(matches!(b.command, Command::Verb { .. }));
    assert!(matches!(parsed("--version").command, Command::Version));
}

#[test]
fn every_verb_of_the_index_parses() {
    for v in [
        "init",
        "check",
        "derive",
        "lock a",
        "unlock a",
        "update p",
        "sync",
        "fmt",
        "fix --decide",
        "show a",
        "explain R25201",
        "why r",
        "view",
        "view inspect",
        "diff a",
        "key new k",
        "seal f --by o --because t --expires 2027-01-01",
        "adopt a",
        "rebind a",
        "test",
        "identify a --from r",
        "cosim c",
        "coverage",
        "bench plan b",
        "impact",
        "adapter pin d",
        "gc",
        "reproduce",
        "vary s r",
        "build",
    ] {
        parsed(v);
    }
}

#[test]
fn an_argument_outside_the_grammar_is_m00104() {
    for bad in [
        "",
        "frobnicate",
        "chek",
        "check --bogus",
        "check --format",
        "check --format xml",
        "check --format json --format text",
        "check --workspace",
        "check --workspace a --workspace b",
        "check --format=json",
        "--version check",
        "--version --format json",
        "key",
        "key old k",
        "bench",
        "adapter wipe",
        "check -x",
        "check --as-of",
        "gc --stale",
    ] {
        assert_eq!(refused(bad), "M00104", "`lithos {bad}`");
    }
}

#[test]
fn a_refused_command_line_has_span_null_and_names_the_nearest() {
    let dir = bare_dir("near");
    let r = run_in("--format json chek", &dir);
    let out = String::from_utf8(r.stdout).unwrap();
    let first: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    assert_eq!(first["code"], "M00104");
    assert_eq!(first["slug"], "argument_unresolved");
    assert_eq!(first["v"], 1);
    assert!(first["span"].is_null());
    assert!(first["fixit"]["text"].as_str().unwrap().contains("`check`"));
    assert_eq!(r.exit, 1);
}

#[test]
fn version_prints_build_none_and_exits_0() {
    let r = run_in("--version", &bare_dir("ver"));
    assert_eq!(r.exit, 0);
    assert_eq!(
        String::from_utf8(r.stdout).unwrap(),
        format!("lithos {} build=none\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn no_workspace_is_m00125_for_every_verb_but_init() {
    let dir = bare_dir("nows");
    for v in ["check", "derive", "gc", "build"] {
        let r = run_in(&format!("--format json {v}"), &dir);
        assert_eq!(r.exit, 1, "{v}");
        let out = String::from_utf8(r.stdout).unwrap();
        let first: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
        assert_eq!(first["code"], "M00125", "{v}");
        assert!(first["span"].is_null(), "{v}");
        let last: serde_json::Value = serde_json::from_str(out.lines().last().unwrap()).unwrap();
        assert_eq!(last["summary"], true);
        assert_eq!(last["exit"], 1);
    }
    // `init` runs without one: it is simply not built here.
    let r = run_in("init", &dir);
    assert_eq!(r.exit, 3);
    assert!(
        String::from_utf8(r.stderr)
            .unwrap()
            .contains("lithos: not built: init")
    );
}

#[test]
fn a_manifest_without_a_workspace_table_is_not_a_workspace() {
    let dir = bare_dir("nowst");
    std::fs::write(dir.join("lithos.toml"), "edition = \"2026\"\n").unwrap();
    let r = run_in("check", &dir);
    assert_eq!(r.exit, 1);
    assert!(
        String::from_utf8(r.stdout)
            .unwrap()
            .starts_with("M00125 manifest_incomplete")
    );
}

#[test]
fn the_workspace_is_found_in_an_ancestor_and_by_the_flag() {
    let ws = workspace("anc");
    let sub = ws.join("a").join("b");
    std::fs::create_dir_all(&sub).unwrap();
    assert_eq!(run_in("check", &sub).exit, 3);
    let far = bare_dir("far");
    assert_eq!(run_in("check", &far).exit, 1);
    let r = run(
        &[
            "--workspace".to_owned(),
            ws.to_string_lossy().into_owned(),
            "check".to_owned(),
        ],
        &far,
    );
    assert_eq!(r.exit, 3);
}

#[test]
fn an_invalid_manifest_is_refused_not_skipped() {
    let dir = bare_dir("badtoml");
    std::fs::write(dir.join("lithos.toml"), "this is = = not toml").unwrap();
    let r = run_in("check", &dir);
    assert_eq!(r.exit, 1);
    assert!(
        String::from_utf8(r.stdout)
            .unwrap()
            .starts_with("M00125 manifest_incomplete")
    );
}

#[test]
fn every_other_verb_is_named_not_built_and_exits_3() {
    let ws = workspace("nb");
    for v in [
        "check",
        "check --release",
        "check --readonly",
        "check --ladder",
        "derive",
        "lock a",
        "fmt",
        "show a",
        "explain R25201",
        "test",
        "build",
        "gc",
        "vary s r",
        "bench plan b",
    ] {
        let r = run_in(v, &ws);
        assert_eq!(r.exit, 3, "{v}");
        let err = String::from_utf8(r.stderr).unwrap();
        let verb = v.split_whitespace().next().unwrap();
        assert!(
            err.contains(&format!("lithos: not built: {verb}")),
            "{v}: {err}"
        );
        assert!(err.contains("a limit of this toolchain build"), "{v}");
        assert!(!r.stdout.is_empty(), "{v}: the summary line is printed");
    }
}

#[test]
fn json_mode_prints_the_one_summary_object_with_the_class() {
    let ws = workspace("json");
    let r = run_in("--format json check", &ws);
    let out = String::from_utf8(r.stdout).unwrap();
    assert_eq!(out.lines().count(), 1);
    let s: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(s["v"], 1);
    assert_eq!(s["summary"], true);
    assert_eq!(s["verb"], "check");
    assert_eq!(s["exit"], 3);
    assert_eq!(s["counts"]["error"], 0);
}

#[test]
fn nothing_is_written_by_any_run() {
    let ws = workspace("nowrite");
    let before: Vec<_> = std::fs::read_dir(&ws)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    for v in ["check", "derive", "frobnicate", "init"] {
        let _ = run_in(v, &ws);
    }
    let after: Vec<_> = std::fs::read_dir(&ws)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(before, after);
}

#[test]
fn a_number_looking_argument_is_passed_through_as_text() {
    // The CLI holds no numeric type: `--as-of` dates and subjects are strings (LC2 mixed precision).
    let a = parsed("check --readonly --as-of 2027-01-01");
    let Command::Verb { flags, .. } = a.command else {
        panic!("a verb")
    };
    assert!(flags.contains(&("--as-of".to_owned(), Some("2027-01-01".to_owned()))));
    let a = parsed("explain 1e400");
    let Command::Verb { positionals, .. } = a.command else {
        panic!("a verb")
    };
    assert_eq!(positionals, vec!["1e400".to_owned()]);
}
