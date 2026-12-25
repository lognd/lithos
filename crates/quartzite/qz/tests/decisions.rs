//! Open decisions and located refusals through `qz::build_program` (ticket ~X8K71R6; r5 newbie
//! audit). Every case is `e2e/blinky` with one edit of its source text.
//!
//! Spec: quartzite 16.2 (`Q37203 decision_reset_cause_unread`, `Q07216
//! decision_startup_identity_missing`), 21.4 (`Q37202 decision_watchdog_missing`, `Q37210
//! unsupervised_context`, `Q34303 wdt_task_listed_twice`), 27.4 (`R26344 waiver_ceiling_exceeded`,
//! `Q10207 waiver_because_missing`, `Q10211 waiver_expires_missing`), 27.5 (`Q17203
//! policy_relaxation_unwaived`, `Q10321 spelling_deleted_policy_entry`), lithos 3 (`R10201
//! syntax_unexpected`: parsing resumes at an item head that starts a line); decision N14-L417
//! (a refusal carries file, line, column and plain words).

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_front::{File, FrontDefect, Refusal};
use quartzite_lir::Symbol;
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use qz::{Built, ProgramFailure, ProgramInput, build_program};

struct Case {
    program: Symbol,
    path: String,
    source: String,
    carries: Vec<(String, Vec<u8>)>,
    facts: Vec<(String, Vec<u8>)>,
}

fn read(rel: &str) -> Vec<u8> {
    let p = corpus::repo_root().join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn blinky() -> Case {
    let c = corpus::find(CaseKind::E2eSource, "blinky").expect("e2e/blinky");
    let st = corpus::read_source(&c.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let files = |l: &[String]| l.iter().map(|p| (p.clone(), read(p))).collect::<Vec<_>>();
    Case {
        program: Symbol::new(st.program.as_str()),
        path: st.sources[0].clone(),
        source: String::from_utf8(read(&st.sources[0])).expect("UTF-8"),
        carries: files(&st.carries),
        facts: files(&st.facts),
    }
}

fn build(c: &Case, source: &str) -> Result<Built, ProgramFailure> {
    let refs = |v: &[(String, Vec<u8>)]| -> Vec<(String, Vec<u8>)> { v.to_vec() };
    let (k, f) = (refs(&c.carries), refs(&c.facts));
    let k: Vec<File<'_>> = k.iter().map(|(p, b)| File { path: p, bytes: b }).collect();
    let f: Vec<File<'_>> = f.iter().map(|(p, b)| File { path: p, bytes: b }).collect();
    let s = [File {
        path: &c.path,
        bytes: source.as_bytes(),
    }];
    build_program(
        &ProgramInput {
            program: &c.program,
            sources: &s,
            carries: &k,
            facts: &f,
        },
        &native_thumb(),
        thumb(),
    )
}

/// `from` replaced by `to` in Blinky; `from` must be there.
fn edit(c: &Case, from: &str, to: &str) -> String {
    assert!(c.source.contains(from), "blinky.qz holds `{from}`");
    c.source.replacen(from, to, 1)
}

/// Blinky without the whole line that starts with `head`.
fn without_line(c: &Case, head: &str) -> String {
    let line = c
        .source
        .lines()
        .find(|l| l.starts_with(head))
        .unwrap_or_else(|| panic!("blinky.qz has a line `{head}..`"));
    c.source.replacen(&format!("{line}\n"), "", 1)
}

fn codes(r: Result<Built, ProgramFailure>, what: &str) -> Vec<String> {
    match r {
        Err(ProgramFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        Err(other) => panic!("{what}: want user codes, got {other:?}"),
        Ok(_) => panic!("{what}: built silently"),
    }
}

fn refusal(r: Result<Built, ProgramFailure>, what: &str) -> Refusal {
    match r {
        Err(ProgramFailure::Front(FrontDefect::UnsupportedAt(x))) => x,
        Err(other) => panic!("{what}: want a located refusal, got {other:?}"),
        Ok(_) => panic!("{what}: built silently"),
    }
}

#[test]
fn blinky_still_builds() {
    let c = blinky();
    build(&c, &c.source).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn no_supervise_root_is_q37202() {
    let c = blinky();
    assert_eq!(
        codes(build(&c, &without_line(&c, "watchdog ")), "no line"),
        ["Q37202"]
    );
}

#[test]
fn a_task_no_leaf_names_is_q37210_and_a_leaf_twice_is_q34303() {
    let c = blinky();
    let none = edit(&c, "{ watch blink; }", "{ }");
    assert_eq!(codes(build(&c, &none), "no watch"), ["Q37210"]);
    let twice = edit(&c, "{ watch blink; }", "{ watch blink; watch blink; }");
    assert_eq!(codes(build(&c, &twice), "watch twice"), ["Q34303"]);
}

#[test]
fn no_reset_cause_let_is_q37203() {
    let c = blinky();
    assert_eq!(
        codes(build(&c, &without_line(&c, "let cause")), "no let"),
        ["Q37203"]
    );
}

#[test]
fn no_startup_identity_decision_is_q07216() {
    let c = blinky();
    let src = edit(
        &c,
        r#"startup.identity: unchecked assumed(because: "the board states no identity to compare", expires: "2027-12-31"), waivers: 1"#,
        "waivers: 0",
    );
    assert_eq!(codes(build(&c, &src), "no identity"), ["Q07216"]);
    // `check` over a board with `identity: none`
    let check = edit(
        &c,
        r#"startup.identity: unchecked assumed(because: "the board states no identity to compare", expires: "2027-12-31"), waivers: 1"#,
        "startup.identity: check",
    );
    assert_eq!(
        codes(build(&c, &check), "check without identity"),
        ["Q07216"]
    );
    // `unchecked` without its waiver
    let bare = edit(
        &c,
        r#"startup.identity: unchecked assumed(because: "the board states no identity to compare", expires: "2027-12-31"), waivers: 1"#,
        "startup.identity: unchecked",
    );
    assert_eq!(codes(build(&c, &bare), "bare unchecked"), ["Q07216"]);
}

#[test]
fn a_program_without_policy_names_every_open_decision() {
    let c = blinky();
    let got = codes(build(&c, &without_line(&c, "policy ")), "no policy");
    assert!(got.contains(&"Q07216".to_owned()), "{got:?}");
    assert!(got.contains(&"Q37209".to_owned()), "{got:?}");
}

#[test]
fn waivers_over_the_ceiling_are_r26344() {
    let c = blinky();
    let src = edit(&c, "waivers: 1 }", "waivers: 0 }");
    assert_eq!(codes(build(&c, &src), "ceiling 0"), ["R26344"]);
    let src = edit(&c, "waivers: 1 }", "}");
    assert_eq!(codes(build(&c, &src), "ceiling unwritten"), ["R26344"]);
}

#[test]
fn a_waiver_needs_because_and_expires() {
    let c = blinky();
    let src = edit(
        &c,
        r#"because: "the board states no identity to compare", expires: "2027-12-31""#,
        r#"because: """#,
    );
    assert_eq!(codes(build(&c, &src), "empty because"), ["Q10207"]);
    let src = edit(
        &c,
        r#"because: "the board states no identity to compare", expires: "2027-12-31""#,
        r#"because: "no strap""#,
    );
    assert_eq!(codes(build(&c, &src), "no expires"), ["Q10211"]);
}

#[test]
fn a_relaxed_std_entry_needs_its_waiver() {
    let c = blinky();
    let src = edit(
        &c,
        "task.budget: explicit,",
        "supervision.watchdog: optional,",
    );
    assert_eq!(codes(build(&c, &src), "unwaived"), ["Q17203"]);
    // waived and counted: the root may go, and nothing else asks for it
    let src = edit(
        &c,
        "task.budget: explicit,",
        r#"supervision.watchdog: optional assumed(because: "bench", expires: "2027-06-30"),"#,
    )
    .replace("waivers: 1 }", "waivers: 2 }");
    let src = src.replacen(
        src.lines()
            .find(|l| l.starts_with("watchdog "))
            .expect("the watchdog line"),
        "",
        1,
    );
    // The waiver is read and no code asks for the root; with a budget timer and no watchdog the
    // panic path would wait forever, so this toolchain refuses it as a form not built
    // (N14-Q266 (3), ticket ~RKT54G3).
    match build(&c, &src) {
        Err(ProgramFailure::Mid(quartzite_mid::MidDefect::UnsupportedAt(r))) => {
            assert_eq!(r.form.as_str(), "panic", "waived: {r}");
        }
        Err(other) => panic!("waived: want the `panic` refusal, got {other:?}"),
        Ok(_) => panic!("waived: built an image whose panic path waits forever"),
    }
}

#[test]
fn deleted_and_unknown_policy_keys_are_refused() {
    let c = blinky();
    let src = edit(&c, "task.budget: explicit,", "timing.overrun: fault,");
    assert_eq!(codes(build(&c, &src), "deleted"), ["Q10321"]);
    let src = edit(&c, "task.budget: explicit,", "parts.sparkle: on,");
    let r = refusal(build(&c, &src), "unknown key");
    assert_eq!((r.form.as_str(), r.span.line), ("parts.sparkle", 2));
}

// The board's `unused u2: analog;` covers every unconnected MCU pin, so the program's entry has
// nothing to act on (quartzite 16.2; N14-Q150, N14-Q195).
#[test]
fn pins_unused_is_a_policy_key() {
    let c = blinky();
    for mode in ["pull_down", "analog"] {
        let entry = format!("task.budget: explicit, pins.unused: {mode},");
        let src = edit(&c, "task.budget: explicit,", &entry);
        build(&c, &src).unwrap_or_else(|e| panic!("{mode}: {e}"));
    }
    let src = edit(
        &c,
        "task.budget: explicit,",
        "task.budget: explicit, pins.unused: drive_low,",
    );
    let r = refusal(build(&c, &src), "drive_low");
    assert_eq!((r.form.as_str(), r.span.line), ("drive_low", 2));
}

#[test]
fn an_inner_attribute_is_refused_at_its_place_in_plain_words() {
    let c = blinky();
    let src = format!("#![profile(bringup)]\n{}", c.source);
    let r = refusal(build(&c, &src), "#![");
    assert_eq!(r.form, "#![");
    assert_eq!(
        (r.span.file.as_str(), r.span.line, r.span.col),
        (c.path.as_str(), 1, 1)
    );
    assert!(r.what.contains("profile"), "{}", r.what);
    let shown = ProgramFailure::Front(FrontDefect::UnsupportedAt(r)).to_string();
    assert!(
        shown.starts_with(&format!(
            "{}:1:1: not supported by this toolchain: ",
            c.path
        )),
        "{shown}"
    );
}

#[test]
fn a_value_outside_the_subset_is_refused_at_its_column() {
    let c = blinky();
    let src = edit(&c, "led.set(on);", "led.set(led.is_set());");
    let r = refusal(build(&c, &src), "is_set");
    let line = src
        .lines()
        .position(|l| l.contains("led.is_set()"))
        .expect("line")
        + 1;
    let col = src
        .lines()
        .nth(line - 1)
        .expect("line")
        .find("led.is_set")
        .expect("col")
        + 1;
    assert_eq!(r.form, "led");
    assert_eq!((r.span.line as usize, r.span.col as usize), (line, col));
    assert!(r.what.contains("led.is_set()"), "{}", r.what);
}

#[test]
fn a_missing_semicolon_points_at_itself() {
    let c = blinky();
    let src = edit(&c, "budget 20us;", "budget 20us");
    let got = build(&c, &src);
    let Err(ProgramFailure::User(ds)) = got else {
        panic!("want R10201, got {got:?}");
    };
    assert_eq!(ds.len(), 1, "{ds:#?}");
    assert_eq!(ds[0].code().to_string(), "R10201");
    let line = src
        .lines()
        .position(|l| l.starts_with("run blink"))
        .expect("run")
        + 1;
    let col = src
        .lines()
        .nth(line - 1)
        .expect("run")
        .find("20us")
        .expect("20us")
        + 5;
    let d = format!("{:?}", ds[0]);
    assert!(
        d.contains(&format!("line: {line}, col: {col}")),
        "the finding is at the end of `20us` ({line}:{col}): {d}"
    );
    // and inside a task body
    let src = edit(
        &c,
        "on = not on; led.set(on);",
        "on = not on\n    led.set(on);",
    );
    assert_eq!(codes(build(&c, &src), "statement"), ["R10201"]);
}

#[test]
fn a_halting_panic_is_refused() {
    let c = blinky();
    let src = edit(&c, "panic: reset_after(blackbox),", "panic: halt,");
    let r = refusal(build(&c, &src), "halt");
    assert_eq!(r.form, "halt");
}
