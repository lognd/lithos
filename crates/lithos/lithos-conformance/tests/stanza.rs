//! `expect.toml` schema 1 (lithos 11.11): parsing and the stanza lint.

use lithos_conformance::stanza::{Kind, Stanza, Status};

/// The annotated stanza of lithos 14.1.7 (`Q25508 nonfinite_into_state`), verbatim.
const Q25508: &str = r#"# case: conformance/quartzite/Q25508_nonfinite_into_state/
schema = 1
code = "Q25508"
slug = "nonfinite_into_state"
emitter = "quartzite"            # product, or "kernel(ledger_join)", or a K6a role
stage = 2                         # the code's stage digit (CANON K30)
[[refuse]]
at = "src/main.qz:4:26"           # file:line:col of the primary span, relative to refuse/
message_contains = ["q_ref", "to(f32, .check)"]
witness = {}                      # structured witness fields the code defines
[accept]
allow = []                        # codes tolerated in accept/
"#;

/// The runner stanza of `T50405 fidelity_requirement_unmet` (lithos 11.11), verbatim.
const T50405: &str = r#"# case: conformance/lithos/T50405_fidelity_requirement_unmet/
schema = 1
code = "T50405"
slug = "fidelity_requirement_unmet"
emitter = "runner"
stage = 5
also_allow = ["C53723", "C53905", "R26301"]
[[refuse]]
at = "firmware/esc.qz:43:90"
message_contains = ["current_step", "dead_time_distortion"]
witness = {}
[accept]
allow = ["C53723", "C53905", "R26301"]
"#;

fn lint(text: &str) -> Vec<String> {
    Stanza::parse(text).expect("parses").lint()
}

#[test]
fn the_q25508_stanza_of_14_1_7_parses_and_lints_clean() {
    let s = Stanza::parse(Q25508).expect("Q25508");
    assert_eq!(s.code.as_deref(), Some("Q25508"));
    assert_eq!(s.kind, Kind::Diagnostic);
    assert_eq!(s.status, Status::Full);
    assert_eq!(s.refuse.len(), 1);
    assert_eq!(s.refuse[0].at, "src/main.qz:4:26");
    assert_eq!(s.refuse[0].message_contains, ["q_ref", "to(f32, .check)"]);
    assert!(s.accept.as_ref().expect("accept").allow.is_empty());
    assert_eq!(s.lint(), Vec::<String>::new());
}

#[test]
fn the_runner_stanza_of_t50405_parses_and_lints_clean() {
    let t = Stanza::parse(T50405).expect("T50405");
    assert_eq!(t.also_allow, ["C53723", "C53905", "R26301"]);
    assert_eq!(t.lint(), Vec::<String>::new());
}

#[test]
fn a_key_outside_the_schema_table_fails() {
    // Appended after `[accept]`, `foo` is a key of that table.
    assert!(Stanza::parse(&format!("{Q25508}\nfoo = 1\n")).is_err());
    assert!(Stanza::parse(&format!("foo = 1\n{Q25508}")).is_err());
    assert!(
        Stanza::parse(&Q25508.replace("witness = {}", "witness = {}\nseverity = \"error\""))
            .is_err()
    );
}

#[test]
fn schema_other_than_1_is_refused() {
    let errs = lint(&Q25508.replace("schema = 1", "schema = 2"));
    assert!(errs.iter().any(|e| e.contains("schema")), "{errs:?}");
}

#[test]
fn a_stage_that_is_not_the_first_digit_fails() {
    let errs = lint(&Q25508.replace("stage = 2 ", "stage = 5 "));
    assert!(errs.iter().any(|e| e.contains("stage")), "{errs:?}");
}

#[test]
fn a_malformed_code_fails() {
    let errs = lint(&Q25508.replace("code = \"Q25508\"", "code = \"Q2550\""));
    assert!(errs.iter().any(|e| e.contains("code")), "{errs:?}");
}

#[test]
fn emitters_are_checked_against_the_closed_list() {
    for ok in [
        "kernel(ledger_join)",
        "kernel(type_spine)",
        "cli",
        "producer",
        "cuprite",
    ] {
        let errs = lint(&Q25508.replace("emitter = \"quartzite\"", &format!("emitter = \"{ok}\"")));
        assert!(errs.is_empty(), "{ok}: {errs:?}");
    }
    for bad in ["kernel(nothing)", "kernel", "qz", ""] {
        let errs =
            lint(&Q25508.replace("emitter = \"quartzite\"", &format!("emitter = \"{bad}\"")));
        assert!(
            errs.iter().any(|e| e.contains("emitter")),
            "{bad}: {errs:?}"
        );
    }
}

#[test]
fn a_full_diagnostic_case_needs_refuse_and_accept() {
    let no_refuse = "schema = 1\ncode = \"Q25508\"\nslug = \"s\"\nemitter = \"quartzite\"\nstage = 2\n[accept]\nallow = []\n";
    assert!(lint(no_refuse).iter().any(|e| e.contains("refuse")));
    let no_accept = Q25508.replace(
        "[accept]\nallow = []                        # codes tolerated in accept/\n",
        "",
    );
    assert!(lint(&no_accept).iter().any(|e| e.contains("accept")));
}

#[test]
fn a_stub_needs_neither_and_may_carry_stub_keys() {
    let stub = "schema = 1\nkind = \"diagnostic\"\nstatus = \"stub\"\ncode = \"C53723\"\nslug = \"regen_latency_unproved\"\nstage = 5\nemitter = \"kernel(ledger_join)\"\ntier = \"v0\"\nsection = \"cuprite 7.5\"\nmessage_contains = []\n";
    let s = Stanza::parse(stub).expect("stub");
    assert_eq!(s.status, Status::Stub);
    assert_eq!(s.lint(), Vec::<String>::new());
}

#[test]
fn stub_only_keys_fail_on_a_full_case() {
    let errs = lint(&format!("tier = \"v0\"\n{Q25508}"));
    assert!(errs.iter().any(|e| e.contains("tier")), "{errs:?}");
}

#[test]
fn entry_one_takes_code_from_the_top_level_and_later_entries_name_theirs() {
    let first_with_code = Q25508.replace(
        "at = \"src/main.qz:4:26\"",
        "code = \"Q25508\"\nat = \"src/main.qz:4:26\"",
    );
    assert!(lint(&first_with_code).iter().any(|e| e.contains("entry 1")));
    let second_without = Q25508.replace(
        "[accept]",
        "[[refuse]]\nat = \"src/main.qz:5:1\"\nmessage_contains = []\nwitness = {}\n[accept]",
    );
    assert!(lint(&second_without).iter().any(|e| e.contains("entry 2")));
    let second_with = Q25508.replace(
        "[accept]",
        "[[refuse]]\ncode = \"Q25509\"\nslug = \"x\"\nat = \"src/main.qz:5:1\"\nmessage_contains = []\nwitness = {}\n[accept]",
    );
    assert_eq!(lint(&second_with), Vec::<String>::new());
}

#[test]
fn at_must_be_path_line_col_one_based() {
    for bad in [
        "src/main.qz:4",
        "src/main.qz:0:1",
        "src/main.qz:4:x",
        ":4:1",
    ] {
        let errs = lint(&Q25508.replace("src/main.qz:4:26", bad));
        assert!(errs.iter().any(|e| e.contains("at")), "{bad}: {errs:?}");
    }
}

#[test]
fn a_defect_case_needs_inject_and_slice_and_differential_need_run() {
    let defect = Q25508.replace("stage = 2 ", "kind = \"defect\"\nstage = 2 ");
    assert!(lint(&defect).iter().any(|e| e.contains("inject")));
    let slice = "schema = 1\nkind = \"slice\"\ncode = \"R26301\"\nslug = \"s\"\nemitter = \"cli\"\nstage = 2\nexit = 0\n";
    assert!(lint(slice).iter().any(|e| e.contains("run")));
}

#[test]
fn an_unknown_top_level_verb_fails() {
    let errs = lint(&format!("verb = \"frobnicate\"\n{Q25508}"));
    assert!(errs.iter().any(|e| e.contains("verb")), "{errs:?}");
    assert!(lint(&format!("verb = \"check --release\"\n{Q25508}")).is_empty());
}

#[test]
fn a_slice_case_carries_no_primary_code() {
    // lithos 14.5.6 lists the slice fields; 11.11 names `schema = 1, kind = "report", verb, args`
    // for a report case. Neither has a primary code.
    let slice = "schema = 1\nkind = \"slice\"\nexit = 0\n[run]\nverb = \"check\"\nargs = []\n[[ledger]]\nrow = \"cuprite:esc_a.hard_fault\"\noutcome = \"proved\"\n";
    assert_eq!(lint(slice), Vec::<String>::new());
}

#[test]
fn a_report_case_carries_no_primary_code() {
    let report = "schema = 1\nkind = \"report\"\nverb = \"check\"\nargs = []\n";
    assert_eq!(lint(report), Vec::<String>::new());
}

#[test]
fn a_diagnostic_case_needs_its_code() {
    let diagnostic_without_code = Q25508.replace("code = \"Q25508\"\n", "");
    assert!(
        lint(&diagnostic_without_code)
            .iter()
            .any(|e| e.contains("code"))
    );
}

#[test]
fn a_differential_stub_needs_no_run_yet() {
    let stub = "schema = 1\nkind = \"differential\"\nstatus = \"stub\"\ncode = \"R26345\"\nslug = \"erasure_violated\"\nstage = 2\nemitter = \"kernel(ledger_join)\"\nedit = \"e\"\n";
    assert_eq!(lint(stub), Vec::<String>::new());
    let full = stub.replace("status = \"stub\"\n", "");
    let errs = lint(&full);
    assert!(errs.iter().any(|e| e.contains("[run]")), "{errs:?}");
    assert!(errs.iter().any(|e| e.contains("flags")), "{errs:?}");
}
