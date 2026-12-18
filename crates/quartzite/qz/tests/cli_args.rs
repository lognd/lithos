//! Slice 3 rows 106 to 108: `qz::parse_args`, the command line of the slice 3 plan
//! section 3.1 (ticket ~31JW9JM, WP-A).
//!
//! Spec: lithos 10.1 Global flags and Per-compiler surface (`qz` verbs); decisions N14-L421 (an
//! argument outside the grammar is `M00104 argument_unresolved`, class 1, `span: null`, the
//! message printing the nearest verbs or flags) and N14-L425 (`--release` is `M00113
//! toolchain_mismatch` in a build that is not an install). Rule 1 of slice 2 section 4: a form of
//! the grammar the slice does not build is refused by name, never skipped.

use qz::{ArgFailure, Args, Format, Verb, parse_args};
use regolith_diag::{Diagnostic, ExitClass, Registry, exit_class, render_json, render_text};

fn argv(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_owned).collect()
}

fn parsed(s: &str) -> Args {
    parse_args(&argv(s)).unwrap_or_else(|f| panic!("`qz {s}`: refused: {f:?}"))
}

/// The one diagnostic of a refused command line.
fn refused_once(s: &str) -> Diagnostic {
    match parse_args(&argv(s)) {
        Err(ArgFailure::User(ds)) => {
            assert_eq!(ds.len(), 1, "`qz {s}`: one diagnostic, got {ds:?}");
            ds.into_iter().next().expect("one")
        }
        other => panic!("`qz {s}`: want ArgFailure::User, got {other:?}"),
    }
}

fn code(d: &Diagnostic) -> String {
    d.code().to_string()
}

fn text(d: &Diagnostic) -> String {
    render_text(d, Registry::builtin()).unwrap_or_else(|e| panic!("{e}"))
}

/// Row 106: every form of section 3.1 parses to its verb, format and workspace.
#[test]
fn the_slice_command_lines_parse() {
    let want = |verb: Verb, format: Format, workspace: Option<&str>| Args {
        verb,
        format,
        workspace: workspace.map(str::to_owned),
        deny_unchecked: false,
    };
    let build = |v: Option<&str>| Verb::Build {
        variant: v.map(str::to_owned),
    };
    let cases: Vec<(&str, Args)> = vec![
        ("check", want(Verb::Check, Format::Text, None)),
        ("check --format text", want(Verb::Check, Format::Text, None)),
        ("check --format json", want(Verb::Check, Format::Json, None)),
        (
            "check --workspace ws",
            want(Verb::Check, Format::Text, Some("ws")),
        ),
        (
            "check --workspace ../a/b --format json",
            want(Verb::Check, Format::Json, Some("../a/b")),
        ),
        (
            "check --format json --workspace ws",
            want(Verb::Check, Format::Json, Some("ws")),
        ),
        ("build", want(build(None), Format::Text, None)),
        ("build --format json", want(build(None), Format::Json, None)),
        ("build fast", want(build(Some("fast")), Format::Text, None)),
        (
            "build fast --format json --workspace ws",
            want(build(Some("fast")), Format::Json, Some("ws")),
        ),
        (
            "build --workspace ws fast",
            want(build(Some("fast")), Format::Text, Some("ws")),
        ),
        ("--version", want(Verb::Version, Format::Text, None)),
    ];
    for (line, args) in cases {
        assert_eq!(parsed(line), args, "`qz {line}`");
    }
}

/// Row 107: every verb and flag of the 10.1 `qz` grammar that the slice does not build is
/// `ArgFailure::Unsupported` naming it (a tool defect, class 3), never a user diagnostic and never
/// skipped; `--release` is the one exception, `M00113 toolchain_mismatch` (N14-L425).
#[test]
fn a_verb_or_flag_the_slice_does_not_build_is_unsupported_naming_it() {
    let cases: [(&str, &str); 15] = [
        ("build --depfile out.d", "--depfile"),
        ("check --format records", "records"),
        ("check --member blinky", "--member"),
        ("check --carries .lithos/run", "--carries"),
        ("check --as-of 2026-12-13", "--as-of"),
        ("check --inject-defect bound_exceeded", "--inject-defect"),
        ("flash", "flash"),
        ("test", "test"),
        ("pin blinky/blinky.qz:3", "pin"),
        ("show hw tim6", "show"),
        ("explain waits blink", "explain"),
        ("profile import", "profile"),
        ("accept", "accept"),
        ("bind", "bind"),
        ("build --depfile out.d fast", "--depfile"),
    ];
    for (line, name) in cases {
        match parse_args(&argv(line)) {
            Err(ArgFailure::Unsupported(s)) => {
                assert!(
                    s.contains(name),
                    "`qz {line}`: `{s}` does not name `{name}`"
                );
            }
            other => panic!("`qz {line}`: want Unsupported naming `{name}`, got {other:?}"),
        }
    }
    for line in ["build --release", "build --release fast"] {
        let d = refused_once(line);
        assert_eq!(code(&d), "M00113", "`qz {line}`: {}", text(&d));
        assert_eq!(exit_class(d.code()), ExitClass::Integrity, "`qz {line}`");
    }
}

/// Row 108: an argument outside the grammar (an unknown verb or flag, a flag without its value,
/// no verb, a second variant) is one `M00104 argument_unresolved`, class 1, `span: null`
/// (N14-L421); a misspelling prints the nearest verb or flag.
#[test]
fn an_argument_outside_the_grammar_is_refused_as_h6_decides() {
    let cases: [(&str, Option<&str>); 9] = [
        ("", None),
        ("chek", Some("check")),
        ("biuld", Some("build")),
        ("check --formt json", Some("--format")),
        ("check --workspce ws", Some("--workspace")),
        ("check --format", None),
        ("check --workspace", None),
        ("check --format yaml", None),
        ("build fast slow", None),
    ];
    for (line, nearest) in cases {
        let d = refused_once(line);
        let t = text(&d);
        assert_eq!(code(&d), "M00104", "`qz {line}`: {t}");
        assert!(
            t.starts_with("M00104 argument_unresolved: "),
            "`qz {line}`: the code prints with its slug: {t}"
        );
        assert_eq!(exit_class(d.code()), ExitClass::Design, "`qz {line}`");
        let j = render_json(&d, Registry::builtin()).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            j["span"].is_null(),
            "`qz {line}`: span is null, got {}",
            j["span"]
        );
        if let Some(n) = nearest {
            assert!(t.contains(n), "`qz {line}`: the message names `{n}`: {t}");
        }
    }
}

/// Q7 (N14-L502): `--deny-unchecked` is taken before or after the verb, once; the equals form,
/// a second copy and `--version` with it are `M00104 argument_unresolved`.
#[test]
fn deny_unchecked_parses_in_any_order_and_never_twice() {
    for line in [
        "check --deny-unchecked",
        "--deny-unchecked check",
        "check --format json --deny-unchecked",
        "build --deny-unchecked fast",
        "build fast --deny-unchecked --workspace ws",
    ] {
        assert!(parsed(line).deny_unchecked, "`qz {line}`");
    }
    for line in ["check", "build fast", "check --format json"] {
        assert!(!parsed(line).deny_unchecked, "`qz {line}`");
    }
    for line in [
        "check --deny-unchecked --deny-unchecked",
        "--deny-unchecked build --deny-unchecked",
        "check --deny-unchecked=1",
        "--version --deny-unchecked",
        "--deny-unchecked",
    ] {
        let d = refused_once(line);
        assert_eq!(code(&d), "M00104", "`qz {line}`: {}", text(&d));
    }
}
