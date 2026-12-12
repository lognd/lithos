//! Running one case directory against a product binary (lithos 11.11, Runner rule).

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lithos_conformance::runner::{
    Invocation, Invoker, Outcome, Raw, Scratch, find_cases, run_case,
};

const STANZA: &str = r#"schema = 1
code = "Q25508"
slug = "nonfinite_into_state"
emitter = "quartzite"
stage = 2
args = ["--as-of", "2027-03-02"]
[[refuse]]
at = "src/main.qz:4:26"
message_contains = ["q_ref"]
witness = {}
[accept]
allow = []
"#;

const REFUSAL: &str = r#"{"v":1,"code":"Q25508","slug":"nonfinite_into_state","severity":"error","span":{"file":"src/main.qz","line":4,"col":26,"end_line":4,"end_col":30},"message":"q_ref may be NaN","fixit":null,"notes":[],"emitter":"quartzite"}"#;

const CLEAN: &str = r#"{"v":1,"summary":true,"verb":"check","selector":null,"counts":{"error":0,"report":0,"proved":0,"graded":0,"unproved":0,"open_obligations":0},"exit":0}"#;

/// A product double: answers by the last directory of the working directory and records calls.
struct Fake {
    calls: RefCell<Vec<Invocation>>,
    refuse: (i32, String),
    accept: (i32, String),
    build_exit: i32,
}

impl Fake {
    fn new(refuse: (i32, &str), accept: (i32, &str)) -> Self {
        Fake {
            calls: RefCell::new(Vec::new()),
            refuse: (refuse.0, refuse.1.to_owned()),
            accept: (accept.0, accept.1.to_owned()),
            build_exit: 0,
        }
    }
}

impl Invoker for Fake {
    fn invoke(&self, inv: &Invocation) -> io::Result<Raw> {
        self.calls.borrow_mut().push(inv.clone());
        // The double writes into its working directory, as a real tool may; the corpus must not change.
        fs::write(inv.cwd.join("written_by_tool.txt"), b"x")?;
        let last = inv
            .cwd
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let (exit, out) = match last {
            "refuse" => self.refuse.clone(),
            "accept" => self.accept.clone(),
            _ => (self.build_exit, String::new()),
        };
        Ok(Raw {
            exit: Some(exit),
            stdout: out.into_bytes(),
        })
    }
}

fn case(root: &Path, name: &str, stanza: &str) -> PathBuf {
    let dir = root.join(name);
    for side in ["refuse", "accept"] {
        fs::create_dir_all(dir.join(side).join("src")).expect("mkdir");
        fs::write(dir.join(side).join("lithos.toml"), "edition = \"0.1\"\n").expect("manifest");
        fs::write(dir.join(side).join("src").join("main.qz"), "// source\n").expect("source");
    }
    fs::write(dir.join("expect.toml"), stanza).expect("stanza");
    fs::write(dir.join("card.md"), "card\n").expect("card");
    dir
}

fn lithos_path(root: &Path) -> PathBuf {
    root.join("install").join("bin").join("lithos")
}

#[test]
fn a_conforming_product_passes_and_is_invoked_as_the_spec_says() {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), "Q25508_nonfinite_into_state", STANZA);
    let fake = Fake::new((1, &format!("{REFUSAL}\n{CLEAN}")), (0, CLEAN));
    let lithos = lithos_path(tmp.path());
    let outcome = run_case(&dir, &lithos, &fake);
    assert_eq!(outcome, Outcome::Pass);

    let calls = fake.calls.borrow();
    assert_eq!(calls.len(), 2);
    for (call, side) in calls.iter().zip(["refuse", "accept"]) {
        assert_eq!(call.program, lithos);
        assert_eq!(
            call.args,
            ["check", "--format", "json", "--as-of", "2027-03-02"]
        );
        assert!(call.cwd.ends_with(side));
        assert!(
            !call.cwd.starts_with(&dir),
            "runs in a scratch copy, never in the corpus"
        );
        let names: Vec<&str> = call.env.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["PATH", "LITHOS"]);
        let path = &call.env[0].1;
        let first = std::env::split_paths(path).next().expect("PATH entry");
        assert_eq!(first, lithos.parent().expect("bin dir"));
        assert_eq!(PathBuf::from(&call.env[1].1), lithos);
    }
    assert!(!dir.join("refuse").join("written_by_tool.txt").exists());
}

#[test]
fn a_nonconforming_product_fails_with_reasons() {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), "Q25508_nonfinite_into_state", STANZA);
    let fake = Fake::new((0, CLEAN), (0, CLEAN));
    match run_case(&dir, &lithos_path(tmp.path()), &fake) {
        Outcome::Fail(reasons) => assert!(!reasons.is_empty()),
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[test]
fn unparsable_output_fails_the_case() {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), "c", STANZA);
    let fake = Fake::new((1, "garbage"), (0, CLEAN));
    assert!(matches!(
        run_case(&dir, &lithos_path(tmp.path()), &fake),
        Outcome::Fail(_)
    ));
}

#[test]
fn a_stub_is_uncased_and_never_run() {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), "c", &format!("status = \"stub\"\n{STANZA}"));
    let fake = Fake::new((1, ""), (0, ""));
    assert!(matches!(
        run_case(&dir, &lithos_path(tmp.path()), &fake),
        Outcome::Uncased(_)
    ));
    assert!(fake.calls.borrow().is_empty());
}

#[test]
fn a_kind_the_runner_does_not_implement_is_not_run_never_passed() {
    let tmp = Scratch::new().expect("tmp");
    let report = "schema = 1\nkind = \"report\"\ncode = \"Q25508\"\nslug = \"s\"\nemitter = \"quartzite\"\nstage = 2\n";
    let dir = case(tmp.path(), "c", report);
    let fake = Fake::new((0, CLEAN), (0, CLEAN));
    assert!(matches!(
        run_case(&dir, &lithos_path(tmp.path()), &fake),
        Outcome::NotRun(_)
    ));
}

#[test]
fn a_short_carry_fixture_form_is_not_run_until_expansion_exists() {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), "c", STANZA);
    fs::create_dir_all(dir.join("refuse").join("carries")).expect("mkdir");
    fs::write(dir.join("refuse").join("carries").join("carries.toml"), "").expect("carries");
    let fake = Fake::new((1, REFUSAL), (0, CLEAN));
    assert!(matches!(
        run_case(&dir, &lithos_path(tmp.path()), &fake),
        Outcome::NotRun(_)
    ));
}

#[test]
fn an_invalid_stanza_is_reported_and_not_run() {
    let tmp = Scratch::new().expect("tmp");
    let dir = case(tmp.path(), "c", &STANZA.replace("schema = 1", "schema = 2"));
    let fake = Fake::new((1, REFUSAL), (0, CLEAN));
    assert!(matches!(
        run_case(&dir, &lithos_path(tmp.path()), &fake),
        Outcome::Invalid(_)
    ));
    assert!(fake.calls.borrow().is_empty());
}

fn build_case(root: &Path) -> PathBuf {
    case(
        root,
        "c",
        &format!("build = \"python3 build_fixture.py out\"\n{STANZA}"),
    )
}

#[test]
fn the_build_line_runs_first_in_the_scratch_case_root() {
    let tmp = Scratch::new().expect("tmp");
    let dir = build_case(tmp.path());
    let fake = Fake::new((1, &format!("{REFUSAL}\n{CLEAN}")), (0, CLEAN));
    assert_eq!(
        run_case(&dir, &lithos_path(tmp.path()), &fake),
        Outcome::Pass
    );
    let calls = fake.calls.borrow();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].program, PathBuf::from("python3"));
    assert_eq!(calls[0].args, ["build_fixture.py", "out"]);
    assert!(!calls[0].cwd.starts_with(&dir));
}

#[test]
fn a_failing_build_line_fails_the_case_before_any_run() {
    let tmp = Scratch::new().expect("tmp");
    let dir = build_case(tmp.path());
    let failing = Fake {
        build_exit: 1,
        ..Fake::new((1, REFUSAL), (0, CLEAN))
    };
    let outcome = run_case(&dir, &lithos_path(tmp.path()), &failing);
    let calls = failing.calls.borrow().len();
    assert!(
        matches!(outcome, Outcome::Fail(_)) && calls == 1,
        "{outcome:?}, {calls} calls"
    );
}

#[test]
fn case_discovery_skips_underscore_directories_and_sorts() {
    let tmp = Scratch::new().expect("tmp");
    let root = tmp.path().join("conformance");
    case(&root.join("quartzite"), "Q2", STANZA);
    case(&root.join("quartzite"), "Q1", STANZA);
    case(
        &root.join("quartzite").join("_fixtures"),
        "not_a_case",
        STANZA,
    );
    let found = find_cases(&root).expect("walk");
    let want = [
        root.join("quartzite").join("Q1"),
        root.join("quartzite").join("Q2"),
    ];
    assert_eq!(found, want);
}

#[test]
fn outcome_labels_are_the_printed_words() {
    let labels = [
        Outcome::Pass.label(),
        Outcome::Fail(vec![]).label(),
        Outcome::Uncased(String::new()).label(),
        Outcome::NotRun(String::new()).label(),
        Outcome::Invalid(vec![]).label(),
    ];
    assert_eq!(labels, ["pass", "fail", "uncased", "not_run", "invalid"]);
}

#[test]
fn a_scratch_directory_is_removed_when_dropped() {
    let scratch = Scratch::new().expect("scratch");
    let path = scratch.path().to_path_buf();
    fs::write(path.join("f"), b"x").expect("write");
    drop(scratch);
    assert!(!path.exists());
}
