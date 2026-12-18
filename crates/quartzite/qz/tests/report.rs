//! Slice 3 rows 109 to 114: `qz::render`, and `qz::artifacts` (N14-L422), pure (ticket ~31JW9JM,
//! WP-A).
//!
//! Spec: lithos 10.1 Exit codes and machine output (text form, JSON stream, summary object, one
//! order over classes 5, 4, 3, 2, 1, 0), Outcomes without a code (decisions N14-L423 not-checked
//! block, N14-L426 tool defect line, N14-L427 io line), Per-compiler surface (N14-L422 file
//! names); CANON K13 (a code never prints bare); the slice 3 plan sections 3.4, 3.5.

use lithos_protocol as proto;
use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_front::File;
use quartzite_lir::print_unit;
use quartzite_mc::thumb;
use quartzite_mid::UNCHECKED_SLICE_2;
use quartzite_native::native_thumb;
use quartzite_obj::annotation_to_json;
use qz::{Defect, Format, ProgramInput, Rendered, RunOutcome, artifacts, build_program, render};
use regolith_diag::{Code, Diagnostic, ExitClass, Registry, Span, Symbol};

const NOTE: &str = "  = note: a defect or a limit of this toolchain, not an error in the workspace";
/// The note after a form not built (N14-L429).
const NOT_BUILT_NOTE: &str =
    "  = note: a limit of this toolchain build; the workspace may be valid as written";

/// The not-checked names the command line adds to those of the outcome (slice 3 plan 3.5,
/// N14-L423, N14-L425, N14-L418); `board_carry_authored` comes with the outcome, since only the
/// load knows the carry read was authored.
const CLI_UNCHECKED: [&str; 6] = [
    "toolchain_pin",
    "package_hash",
    "lock",
    "run_cache_fresh",
    "build_report",
    "image_bin",
];

fn reg() -> &'static Registry {
    Registry::builtin()
}

fn c(s: &str) -> Code {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e:?}"))
}

fn span(file: &str, line: u32, col: u32) -> Span {
    Span {
        file: file.to_owned(),
        line,
        col,
        end_line: line,
        end_col: col + 1,
    }
}

fn outcome(verb: &'static str) -> RunOutcome {
    RunOutcome {
        verb,
        selector: None,
        diagnostics: Vec::new(),
        defect: None,
        more_defects: Vec::new(),
        io: None,
        written: Vec::new(),
        ledger_line: None,
        unchecked: Vec::new(),
        claims_line: None,
        tests: None,
        waivers: Vec::new(),
        self_check: None,
    }
}

fn syntax() -> Diagnostic {
    Diagnostic::new(c("R10201"))
        .arg("token", "`}`")
        .span(span("blinky/blinky.qz", 12, 5))
}

fn manifest() -> Diagnostic {
    Diagnostic::new(c("M00125"))
        .arg("file", "lithos.toml")
        .arg("key", "edition")
        .arg("line", "edition = \"0.1\"")
        .span(span("lithos.toml", 1, 1))
}

fn bare(code: &str) -> Diagnostic {
    Diagnostic::new(c(code))
}

fn utf8(b: &[u8], what: &str) -> String {
    String::from_utf8(b.to_vec()).unwrap_or_else(|e| panic!("{what} is not UTF-8: {e}"))
}

fn lines(b: &[u8], what: &str) -> Vec<String> {
    utf8(b, what).lines().map(str::to_owned).collect()
}

/// Every token of the shape of a code (a capital letter and five digits) is followed by a space
/// and the registered slug (CANON K13).
fn assert_no_bare_code(text: &str, what: &str) {
    let b = text.as_bytes();
    for i in 0..b.len().saturating_sub(5) {
        let is_code = b[i].is_ascii_uppercase()
            && b[i + 1..i + 6].iter().all(u8::is_ascii_digit)
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric())
            && b.get(i + 6).is_none_or(|x| !x.is_ascii_alphanumeric());
        if !is_code {
            continue;
        }
        let code = &text[i..i + 6];
        let slug = reg()
            .get(c(code))
            .unwrap_or_else(|| panic!("{what}: unregistered code {code} printed"))
            .slug();
        assert!(
            text[i + 6..].starts_with(&format!(" {slug}")),
            "{what}: {code} printed without its slug `{slug}`:\n{text}"
        );
    }
}

fn summary_of(line: &str) -> proto::Summary {
    serde_json::from_str(line).unwrap_or_else(|e| panic!("not a summary object ({e}): {line}"))
}

fn json(o: &RunOutcome) -> (Rendered, Vec<String>) {
    let r = render(o, Format::Json, reg());
    let l = lines(&r.stdout, "json stdout");
    (r, l)
}

/// Row 109: a diagnostic prints `<code> <slug>: <message>`, `  --> <file>:<line>:<col>`, and a
/// `  = fix: ` line when its registry row has a fix-it; no code prints bare (D1, CANON K13).
#[test]
fn a_diagnostic_prints_code_slug_span_and_fix_and_never_a_bare_code() {
    let mut o = outcome("check");
    o.diagnostics = vec![syntax(), manifest()];
    let r = render(&o, Format::Text, reg());
    let out = utf8(&r.stdout, "text stdout");
    for (d, head, at) in [
        (
            syntax(),
            "R10201 syntax_unexpected: ",
            "  --> blinky/blinky.qz:12:5",
        ),
        (
            manifest(),
            "M00125 manifest_incomplete: ",
            "  --> lithos.toml:1:1",
        ),
    ] {
        let ls: Vec<&str> = out.lines().collect();
        let k = ls
            .iter()
            .position(|l| l.starts_with(head))
            .unwrap_or_else(|| panic!("no line starts `{head}`:\n{out}"));
        assert_eq!(
            ls.get(k + 1).copied(),
            Some(at),
            "span line after `{head}`:\n{out}"
        );
        let has_fix = reg().get(d.code()).and_then(|row| row.fixit()).is_some();
        if has_fix {
            assert!(
                ls[k + 2..]
                    .iter()
                    .take_while(|l| l.starts_with("  "))
                    .any(|l| l.starts_with("  = fix: ")),
                "`{head}` has a registry fix-it and prints no `  = fix: ` line:\n{out}"
            );
        }
    }
    assert_no_bare_code(&out, "text stdout");
    assert_no_bare_code(&utf8(&r.stderr, "stderr"), "text stderr");
    assert_eq!(r.exit, ExitClass::Design);
}

/// Row 110: `--format json` prints one object per line: each diagnostic in raise order, then one
/// summary; every line parses into the `lithos-protocol` type and carries `"v": 1`.
#[test]
fn the_json_stream_is_one_object_per_diagnostic_then_one_summary() {
    let mut o = outcome("check");
    o.diagnostics = vec![syntax(), manifest()];
    let (r, ls) = json(&o);
    assert_eq!(ls.len(), 3, "two diagnostics and one summary:\n{ls:#?}");
    for (line, want) in ls[..2].iter().zip(["R10201", "M00125"]) {
        let d: proto::Diagnostic = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("not a diagnostic object ({e}): {line}"));
        assert_eq!(d.v, proto::STREAM_VERSION);
        assert_eq!(d.code, want, "raise order");
        assert_eq!(d.slug, reg().get(c(want)).expect("registered").slug());
    }
    let d0: proto::Diagnostic = serde_json::from_str(&ls[0]).expect("parsed above");
    assert_eq!(
        d0.span,
        Some(proto::Span {
            file: "blinky/blinky.qz".to_owned(),
            line: 12,
            col: 5,
            end_line: 12,
            end_col: 6,
        })
    );
    let s = summary_of(&ls[2]);
    assert_eq!(s.v, proto::STREAM_VERSION);
    assert!(s.summary);
    assert_eq!(s.verb, "check");
    assert_eq!(s.selector, None);
    assert_eq!(s.counts.error, 2);
    assert_eq!(s.exit, 1);
    assert_eq!(r.exit, ExitClass::Design);

    let mut b = outcome("build");
    b.selector = Some("fast".to_owned());
    let (_, ls) = json(&b);
    let s = summary_of(ls.last().expect("a summary"));
    assert_eq!(
        (s.verb.as_str(), s.selector.as_deref()),
        ("build", Some("fast"))
    );
}

/// Row 111: a clean run prints exactly one summary object, every count zero, `exit: 0`; the text
/// form prints no diagnostic.
#[test]
fn a_clean_run_prints_one_summary_with_zero_counts() {
    for verb in ["check", "build"] {
        let (r, ls) = json(&outcome(verb));
        assert_eq!(ls.len(), 1, "{verb}: one object:\n{ls:#?}");
        let s = summary_of(&ls[0]);
        let zero = proto::Counts {
            error: 0,
            report: 0,
            proved: 0,
            graded: 0,
            unproved: 0,
            open_obligations: 0,
        };
        assert_eq!((s.verb.as_str(), s.counts, s.exit), (verb, zero, 0));
        assert_eq!(r.exit, ExitClass::Success);
        let t = render(&outcome(verb), Format::Text, reg());
        assert_eq!(t.exit, ExitClass::Success);
        let out = utf8(&t.stdout, "text stdout");
        assert!(
            !out.contains("  --> "),
            "{verb}: a clean run prints no diagnostic:\n{out}"
        );
        assert_no_bare_code(&out, "text stdout");
    }
}

/// Codes raised, the defect, the io failure, the exit wanted.
type ExitCase = (
    Vec<&'static str>,
    Option<Defect>,
    Option<(String, String)>,
    ExitClass,
);

/// Row 112: the exit is the highest class raised, in the order 5, 4, 3, 2, 1, 0; a tool defect is
/// class 3 and an io failure class 2 (N14-L426, N14-L427); the summary's `exit` equals it.
#[test]
fn the_exit_is_the_highest_class_raised() {
    let defect = || Some(Defect::Internal("broken invariant".to_owned()));
    let io = || {
        Some((
            "derived/quartzite/blinky/@default.elf".to_owned(),
            "Access is denied.".to_owned(),
        ))
    };
    let cases: Vec<ExitCase> = vec![
        (vec![], None, None, ExitClass::Success),
        (vec!["R10201"], None, None, ExitClass::Design),
        (
            vec!["R10201", "M00109"],
            None,
            None,
            ExitClass::Infrastructure,
        ),
        (vec!["M00109", "R26310"], None, None, ExitClass::ToolDefect),
        (
            vec!["R26310", "M00115", "R10201"],
            None,
            None,
            ExitClass::ReadonlyWouldWrite,
        ),
        (
            vec!["R10201", "M00113", "M00115", "M00109"],
            None,
            None,
            ExitClass::Integrity,
        ),
        (vec!["R10201"], defect(), None, ExitClass::ToolDefect),
        (vec![], None, io(), ExitClass::Infrastructure),
        (vec!["R10201"], None, io(), ExitClass::Infrastructure),
        (vec![], defect(), io(), ExitClass::ToolDefect),
        (vec!["M00113"], defect(), None, ExitClass::Integrity),
        (
            vec!["M00115"],
            defect(),
            io(),
            ExitClass::ReadonlyWouldWrite,
        ),
    ];
    for (codes, d, i, want) in cases {
        let mut o = outcome("build");
        o.diagnostics = codes.iter().map(|k| bare(k)).collect();
        o.defect = d;
        o.io = i;
        for f in [Format::Text, Format::Json] {
            let r = render(&o, f, reg());
            assert_eq!(
                r.exit, want,
                "{codes:?} defect {:?} io {:?} ({f:?})",
                o.defect, o.io
            );
        }
        let (_, ls) = json(&o);
        let s = summary_of(ls.last().expect("a summary"));
        assert_eq!(s.exit, want.code(), "{codes:?}: summary exit");
        assert_eq!(
            ls.len(),
            codes.len() + 1,
            "{codes:?}: diagnostics then the summary"
        );
    }

    // The io line of N14-L427, in both forms, on stderr only.
    let mut o = outcome("build");
    o.io = io();
    for f in [Format::Text, Format::Json] {
        let r = render(&o, f, reg());
        let err = lines(&r.stderr, "stderr");
        assert!(
            err.iter()
                .any(|l| l == "qz: io: derived/quartzite/blinky/@default.elf: Access is denied."),
            "{f:?}: the io line:\n{err:#?}"
        );
        assert!(
            !utf8(&r.stdout, "stdout").contains("qz: io:"),
            "{f:?}: io is no stdout line"
        );
    }
}

/// Row 113: a tool defect is one stderr line `qz: tool defect: <text>`, a form not built one line
/// `qz: not built: <text>` (N14-L429), its place first as `<file>:<line>:<col>: ` when it has one,
/// then the note line of its kind; no diagnostic object and no code; the diagnostics raised
/// before it print as usual (F5, N14-L426).
#[test]
fn a_tool_defect_names_the_form_and_its_line_and_is_no_user_diagnostic() {
    let at = Defect::Unsupported {
        form: "stmt_if".to_owned(),
        at: Some(span("blinky/blinky.qz", 14, 9)),
        what: Some("this toolchain reads `<param>.set(<expr>);` here".to_owned()),
    };
    let cases = [
        (
            at,
            "qz: not built: blinky/blinky.qz:14:9: ",
            "stmt_if",
            NOT_BUILT_NOTE,
        ),
        (
            Defect::Unsupported {
                form: "stmt_while".to_owned(),
                at: None,
                what: None,
            },
            "qz: not built: ",
            "stmt_while",
            NOT_BUILT_NOTE,
        ),
        (
            Defect::Internal("caught panic: index out of bounds".to_owned()),
            "qz: tool defect: ",
            "caught panic: index out of bounds",
            NOTE,
        ),
    ];
    for (defect, head, names, note) in cases {
        let mut o = outcome("build");
        o.defect = Some(defect);
        for f in [Format::Text, Format::Json] {
            let r = render(&o, f, reg());
            assert_eq!(r.exit, ExitClass::ToolDefect, "{names} ({f:?})");
            let err = lines(&r.stderr, "stderr");
            let is_line =
                |l: &String| l.starts_with("qz: tool defect: ") || l.starts_with("qz: not built: ");
            let k = err
                .iter()
                .position(is_line)
                .unwrap_or_else(|| panic!("{names} ({f:?}): no defect line:\n{err:#?}"));
            assert_eq!(
                err.iter().filter(|l| is_line(l)).count(),
                1,
                "{names} ({f:?}): one defect line"
            );
            assert!(
                err[k].starts_with(head),
                "{names} ({f:?}): `{}` starts `{head}`",
                err[k]
            );
            assert!(
                err[k].contains(names),
                "{names} ({f:?}): `{}` names it",
                err[k]
            );
            assert_eq!(
                err.get(k + 1).map(String::as_str),
                Some(note),
                "{names} ({f:?})"
            );
            assert_no_bare_code(&err.join("\n"), "stderr");
            let out = utf8(&r.stdout, "stdout");
            assert!(
                !out.contains("tool defect") && !out.contains("not built"),
                "{names} ({f:?}): stdout:\n{out}"
            );
        }
        let (_, ls) = json(&o);
        assert_eq!(ls.len(), 1, "{names}: the summary only:\n{ls:#?}");
        let s = summary_of(&ls[0]);
        assert_eq!((s.counts.error, s.exit), (0, 3), "{names}");
    }

    // The diagnostics raised before the defect print as usual.
    let mut o = outcome("build");
    o.diagnostics = vec![syntax()];
    o.defect = Some(Defect::Internal("stop".to_owned()));
    let (r, ls) = json(&o);
    assert_eq!(ls.len(), 2, "one diagnostic, then the summary:\n{ls:#?}");
    let d: proto::Diagnostic = serde_json::from_str(&ls[0]).expect("a diagnostic object");
    assert_eq!(d.code, "R10201");
    assert_eq!(summary_of(&ls[1]).exit, 3);
    assert_eq!(r.exit, ExitClass::ToolDefect);
}

/// The not-checked block at the end of stderr: `(n, names)`, or `None` when there is none.
fn unchecked_block(stderr: &[u8]) -> Option<(usize, Vec<String>)> {
    let err = lines(stderr, "stderr");
    let k = err
        .iter()
        .position(|l| l.starts_with("not a release input: "))?;
    let head = &err[k];
    let n: usize = head
        .strip_prefix("not a release input: ")
        .and_then(|s| s.strip_suffix(" checks not run"))
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("head line `{head}`"));
    Some((n, err[k + 1..].to_vec()))
}

/// Row 114: every `build` that writes an image ends its stderr with `not a release input: <n>
/// checks not run` and one name per line: the outcome's names and the command line's own, each
/// once; in both forms, the summary object unchanged (N14-L423). No block when nothing was
/// written.
#[test]
fn a_written_image_always_prints_the_unchecked_list() {
    let mut o = outcome("build");
    o.written = vec![(
        "derived/quartzite/blinky/@default.elf".to_owned(),
        1234,
        format!("sha256:{}", "0".repeat(64)),
    )];
    o.unchecked = UNCHECKED_SLICE_2.to_vec();
    o.unchecked.push("board_carry_authored");
    o.unchecked.push("toolchain_pin");
    o.ledger_line = Some("runtime: tick tim6".to_owned());
    let mut want: Vec<String> = o.unchecked.iter().map(|s| (*s).to_owned()).collect();
    for n in CLI_UNCHECKED {
        if !want.iter().any(|w| w == n) {
            want.push(n.to_owned());
        }
    }
    want.sort();
    for f in [Format::Text, Format::Json] {
        let r = render(&o, f, reg());
        assert_eq!(r.exit, ExitClass::Success, "{f:?}");
        let (n, mut names) = unchecked_block(&r.stderr)
            .unwrap_or_else(|| panic!("{f:?}: no not-checked block on stderr"));
        assert_eq!(
            n,
            names.len(),
            "{f:?}: the count is the number of names after it"
        );
        names.sort();
        assert_eq!(names, want, "{f:?}: the names, each once");
        assert!(
            !utf8(&r.stdout, "stdout").contains("not a release input"),
            "{f:?}: the block is stderr only"
        );
    }
    let (_, ls) = json(&o);
    assert_eq!(ls.len(), 1);
    let v: serde_json::Value = serde_json::from_str(&ls[0]).expect("JSON");
    let mut keys: Vec<&str> = v
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["counts", "exit", "selector", "summary", "v", "verb"],
        "closed summary"
    );

    // Nothing written: no block, for a check and for a refused build.
    let mut chk = outcome("check");
    chk.unchecked = UNCHECKED_SLICE_2.to_vec();
    let mut refused = outcome("build");
    refused.unchecked = UNCHECKED_SLICE_2.to_vec();
    refused.diagnostics = vec![syntax()];
    for o in [chk, refused] {
        for f in [Format::Text, Format::Json] {
            let r = render(&o, f, reg());
            assert!(
                unchecked_block(&r.stderr).is_none(),
                "{} ({f:?}): no block",
                o.verb
            );
        }
    }
}

fn refs(v: &[(String, Vec<u8>)]) -> Vec<File<'_>> {
    v.iter().map(|(p, b)| File { path: p, bytes: b }).collect()
}

/// H7 (N14-L422; no numbered row in the plan): `artifacts` of the `e2e/blinky` build are exactly
/// `<stem>.elf`, `<stem>.lir` (every unit's canonical `LIR@1` text, whole, in unit order) and
/// `<stem>.annotation.json`, under `derived/quartzite/<program>/`.
#[test]
fn the_artifacts_are_the_three_files_of_n14_l422() {
    let read = |rel: &str| {
        let p = corpus::repo_root().join(rel);
        std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    };
    let case = corpus::find(CaseKind::E2eSource, "blinky").expect("e2e/blinky");
    let st = corpus::read_source(&case.path).unwrap_or_else(|e| panic!("corpus: {e}"));
    let own = |l: &[String]| l.iter().map(|p| (p.clone(), read(p))).collect::<Vec<_>>();
    let (s, k, f) = (own(&st.sources), own(&st.carries), own(&st.facts));
    let (sf, kf, ff) = (refs(&s), refs(&k), refs(&f));
    let program = Symbol::new(st.program.as_str());
    let built = build_program(
        &ProgramInput {
            program: &program,
            sources: &sf,
            carries: &kf,
            facts: &ff,
        },
        &native_thumb(),
        thumb(),
    )
    .unwrap_or_else(|e| panic!("e2e/blinky: build_program: {e:?}"));

    let lir: Vec<u8> = built.units.iter().flat_map(print_unit).collect();
    let mut want = vec![
        (
            "derived/quartzite/blinky/@default.annotation.json".to_owned(),
            annotation_to_json(&built.linked.annotation),
        ),
        (
            "derived/quartzite/blinky/@default.elf".to_owned(),
            built.linked.image.elf.clone(),
        ),
        ("derived/quartzite/blinky/@default.lir".to_owned(), lir),
    ];
    let mut got = artifacts(&built, &program, "@default");
    got.sort();
    want.sort();
    let paths = |v: &[(String, Vec<u8>)]| v.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
    assert_eq!(paths(&got), paths(&want), "the three file names");
    for ((p, g), (_, w)) in got.iter().zip(&want) {
        assert!(
            g == w,
            "{p}: bytes differ ({} against {} bytes)",
            g.len(),
            w.len()
        );
    }
    let named = artifacts(&built, &program, "fast");
    assert!(
        named
            .iter()
            .all(|(p, _)| p.starts_with("derived/quartzite/blinky/fast.")),
        "a named variant is the stem: {:?}",
        paths(&named)
    );
}
