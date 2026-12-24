//! `qz` library half: the seam the build tests call in process (lithos 14.4 IC-OBJ `build_units`).
//! The seam from source, `build_program` (IC-QZ), is in `source.rs`. The command line of slice 3
//! (the slice 3 plan section 5; decision N14-L428) is `cli`, `workspace`, `select`,
//! `report` and [`run`]; `workspace` alone reads files, and `lithos-io` alone writes.
//!
//! `build_units` orders the stages: `verify_all`, lower each unit, link, `verify_image`. It opens no
//! file and spawns no process; the binary passes bytes in and writes through `lithos-io`.

use std::path::Path;

mod claims;
mod cli;
mod report;
mod runner;
mod select;
mod source;
mod workspace;

pub use cli::{ArgFailure, Args, Format, Verb, parse_args};
pub use report::{Defect, Rendered, RunOutcome, artifacts, render};
pub use runner::{TestRun, TestTally, Verdict, execute, judge};
pub use select::{Selected, select_program};
#[cfg(debug_assertions)]
pub use source::SKIP_LAYOUT;
pub use source::{
    Built, Graphed, ProgramFailure, ProgramInput, build_program, check_program_graph, region_table,
};
use source::{build_reporting, check_all_reporting, check_reporting};
pub use workspace::{LoadFailure, Loaded, find_root, load_workspace};

use lithos_io::{IoError, Writer};
use quartzite_emit::VerifyDefect;
use quartzite_link::{LinkInput, Linked, RegionTable, link};
use quartzite_lir::{ForeignSym, LirUnit, Refusal, verify_all};
use quartzite_mc::{McTable, thumb};
use quartzite_native::native_thumb;
use quartzite_obj::{Backend, BackendDefect};
use regolith_diag::{Diagnostic, ExitClass, Registry, Symbol};

/// Why a build failed; every variant but `Link` is a tool defect (exit class 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildFailure {
    /// The verifier refused a unit (a defect of stage 6).
    LirRefused(Vec<Refusal>),
    /// The backend failed.
    Backend(BackendDefect),
    /// The linker refused the layout.
    Link(Vec<Diagnostic>),
    /// Stage 9 found a compiler defect.
    Stage9(Vec<VerifyDefect>),
}

/// `verify_all`, lower each unit, link, `verify_image`.
///
/// Every object must carry the `arch` of the region table (29.5.2 `arch`); a mismatch is a
/// [`BackendDefect`], checked before the link.
///
/// # Errors
/// The first stage that fails, as a [`BuildFailure`].
pub fn build_units(
    units: &[LirUnit],
    foreign: &[ForeignSym],
    backend: &dyn Backend,
    regions: &RegionTable,
    table: &McTable,
) -> Result<Linked, BuildFailure> {
    build_units_checked(units, foreign, backend, regions, table, &|_| None).map(|(l, _)| l)
}

/// [`build_units`] with the image self-check of AN8 to AN11 (N14-L522, N14-L523): `facts` makes the
/// facts of the link, or `None` for a program the checks do not cover. The count is the number of
/// checks that ran and passed.
///
/// # Errors
/// As [`build_units`]; an AN8 to AN11 defect is a `BuildFailure::Stage9`.
pub fn build_units_checked(
    units: &[LirUnit],
    foreign: &[ForeignSym],
    backend: &dyn Backend,
    regions: &RegionTable,
    table: &McTable,
    facts: &dyn Fn(&Linked) -> Option<quartzite_emit::ImageFacts>,
) -> Result<(Linked, u32), BuildFailure> {
    let vb = verify_all(units, foreign).map_err(BuildFailure::LirRefused)?;
    let mut objs = Vec::with_capacity(units.len());
    for u in units {
        let o = backend
            .lower(&vb, u, table)
            .map_err(BuildFailure::Backend)?;
        if o.arch != regions.arch {
            return Err(BuildFailure::Backend(BackendDefect::Internal(format!(
                "object of unit {} has arch {}, the region table {}",
                o.unit, o.arch, regions.arch
            ))));
        }
        objs.push(o);
    }
    let linked = link(&LinkInput {
        objs: &objs,
        regions,
        table,
    })
    .map_err(BuildFailure::Link)?;
    let f = facts(&linked);
    let ok =
        quartzite_emit::verify_image_with(&linked.image.elf, &linked.annotation, table, f.as_ref())
            .map_err(BuildFailure::Stage9)?;
    Ok((linked, ok.checks))
}

/// One invocation of the binary, everything but the process exit: parse, load, select, run the
/// stages, write through `lithos-io`, render. Never panics outward: a panic inside is caught and
/// is a tool defect of exit class 3, printed by the line of N14-L426 and no panic message.
///
/// A debug build (the build of `cargo test`) reads one test hook, `QZ_TEST_INJECT=panic`, which
/// panics inside the guard (test plan row 45); a release build has none (lithos 11.15, gate 4).
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3
// frob:tests crates/quartzite/qz/tests/cli.rs::qz_build_on_the_example_writes_the_image_of_row_49
// frob:tests crates/quartzite/qz/tests/cli.rs::each_first_error_is_one_diagnostic_at_the_edited_line
// frob:tests crates/quartzite/qz/tests/cli.rs::version_prints_the_form_h10_decides
// frob:doc docs/using_qz.md#exit-status
pub fn run(argv: &[String], cwd: &Path) -> Rendered {
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_guarded(argv, cwd)));
    std::panic::set_hook(quiet);
    match caught {
        Ok(Printed::Done(r)) => r,
        Ok(Printed::Outcome(o, f)) => render(&o, f, Registry::builtin()),
        Err(p) => {
            let text = p
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "a panic without a message".to_owned());
            let mut o = outcome(verb_word(argv), None);
            o.defect = Some(Defect::Internal(format!("internal failure: {text}")));
            render(&o, format_word(argv), Registry::builtin())
        }
    }
}

/// A command line holding an argument that is not Unicode text: `M00104 argument_unresolved`,
/// `span: null`, class 1 (lithos 10.1, N14-L421), printed in the text form. `shown` is the
/// argument with each invalid unit replaced by U+FFFD.
///
/// # Panics
/// Never: `M00104` is a registered code literal.
// frob:tests crates/quartzite/qz/tests/wp_r_findings.rs::c1_an_argument_that_is_not_unicode_is_m00104
pub fn not_unicode(shown: &str) -> Rendered {
    let mut o = outcome("qz", None);
    o.diagnostics = vec![
        regolith_diag::Diagnostic::new("M00104".parse().expect("a registered code literal"))
            .note(format!(
                "the argument `{shown}` is not Unicode text; this toolchain reads Unicode arguments only"
            ))
            .fixit(regolith_diag::FixIt {
                text: "retype the argument, or rename the path it names with Unicode characters"
                    .to_owned(),
                replace: None,
            }),
    ];
    render(&o, Format::Text, Registry::builtin())
}

/// What a guarded run hands back: printed bytes (`--version`), or an outcome to render.
#[allow(clippy::large_enum_variant)] // one value per run, returned once
enum Printed {
    Done(Rendered),
    Outcome(RunOutcome, Format),
}

/// The verb a command line names, for the summary of a run whose parse did not finish.
fn verb_word(argv: &[String]) -> &'static str {
    match argv
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(String::as_str)
    {
        Some("check") => "check",
        Some("build") => "build",
        Some(v) => [
            "flash", "test", "pin", "show", "explain", "profile", "accept", "bind",
        ]
        .into_iter()
        .find(|k| *k == v)
        .unwrap_or("qz"),
        None => "qz",
    }
}

/// The format a command line asks for, for a run whose parse did not finish.
fn format_word(argv: &[String]) -> Format {
    if argv
        .windows(2)
        .any(|w| w[0] == "--format" && w[1] == "json")
    {
        Format::Json
    } else {
        Format::Text
    }
}

/// An empty outcome of `verb`.
fn outcome(verb: &'static str, selector: Option<String>) -> RunOutcome {
    RunOutcome {
        verb,
        selector,
        diagnostics: Vec::new(),
        defect: None,
        more_defects: Vec::new(),
        io: None,
        written: Vec::new(),
        ledger_line: None,
        unchecked: Vec::new(),
        claims_line: None,
        self_check: None,
        tests: None,
        waivers: Vec::new(),
    }
}

/// A `LoadFailure` into the outcome: diagnostics, a class 3 defect or a class 2 io line.
fn load_failed(mut o: RunOutcome, f: LoadFailure) -> RunOutcome {
    match f {
        LoadFailure::User(ds) => o.diagnostics = ds,
        LoadFailure::Unsupported(form) => {
            o.defect = Some(Defect::Unsupported {
                form,
                at: None,
                what: None,
            });
        }
        LoadFailure::Io(text) => {
            let (path, host) = text.split_once(": ").unwrap_or((text.as_str(), ""));
            o.io = Some((path.to_owned(), host.to_owned()));
        }
    }
    o
}

/// `Q07009 hardware_absent` for an instruction row the architecture file does not state (D9, 16.1b).
fn hardware_absent_row(row: &str) -> Diagnostic {
    Diagnostic::new("Q07009".parse().expect("a registered code"))
        .arg("name", row)
        .arg("layer", "architecture")
        .arg("owner", "the architecture file")
        .arg("thing", format!("the `{row}` instruction"))
        .arg("file or carry", "the architecture file")
        .arg("where, if known", "its `instructions` record")
        .arg(
            "spelling that works here",
            format!("state `{row}: {{ cycles: .. }}` in the `instructions` record of the architecture file, if the core has it"),
        )
        .witness("name", row)
}

/// A `ProgramFailure` into the outcome. `User` and a link refusal are the user's diagnostics;
/// every other variant is a tool defect (exit class 3); a refusal with a place keeps it.
fn program_failed(mut o: RunOutcome, f: ProgramFailure) -> RunOutcome {
    use quartzite_front::FrontDefect;
    use quartzite_mid::MidDefect;
    let unsupported = |form: String| Defect::Unsupported {
        form,
        at: None,
        what: None,
    };
    let defect = match f {
        ProgramFailure::User(ds) | ProgramFailure::Build(BuildFailure::Link(ds)) => {
            o.diagnostics.extend(ds);
            None
        }
        ProgramFailure::Front(FrontDefect::Unsupported(s))
        | ProgramFailure::Mid(MidDefect::Unsupported(s)) => Some(unsupported(s)),
        ProgramFailure::Front(FrontDefect::UnsupportedAt(r))
        | ProgramFailure::Mid(MidDefect::UnsupportedAt(r)) => Some(Defect::Unsupported {
            form: r.form,
            at: Some(r.span),
            what: Some(r.what),
        }),
        ProgramFailure::Front(FrontDefect::Internal(s))
        | ProgramFailure::Mid(MidDefect::Internal(s)) => Some(Defect::Internal(s)),
        ProgramFailure::Build(BuildFailure::Backend(BackendDefect::Unsupported(s))) => {
            Some(unsupported(format!("backend: {s}")))
        }
        ProgramFailure::Build(BuildFailure::Backend(BackendDefect::HardwareAbsent(row))) => {
            o.diagnostics.push(hardware_absent_row(row));
            None
        }
        // N14-L522: a failure of AN8 to AN11 is a defect of the tool chain, class 3, no image.
        ProgramFailure::Build(BuildFailure::Stage9(ds))
            if ds.iter().any(|d| {
                matches!(
                    d,
                    VerifyDefect::AN8 { .. }
                        | VerifyDefect::AN9 { .. }
                        | VerifyDefect::AN10 { .. }
                        | VerifyDefect::AN11 { .. }
                )
            }) =>
        {
            let first = ds
                .iter()
                .find(|d| {
                    matches!(
                        d,
                        VerifyDefect::AN8 { .. }
                            | VerifyDefect::AN9 { .. }
                            | VerifyDefect::AN10 { .. }
                            | VerifyDefect::AN11 { .. }
                    )
                })
                .map(VerifyDefect::what)
                .unwrap_or_default();
            let more = ds.len().saturating_sub(1);
            let tail = if more == 0 {
                String::new()
            } else {
                format!(" (and {more} more)")
            };
            Some(Defect::Internal(format!(
                "image self-check failed: {first}{tail}"
            )))
        }
        ProgramFailure::Build(b) => Some(Defect::Internal(format!("build failed: {b:?}"))),
    };
    // One pass may find several refusals (`qz check`): the first is the defect, the rest follow it.
    if let Some(d) = defect {
        if o.defect.is_none() {
            o.defect = Some(d);
        } else {
            o.more_defects.push(d);
        }
    }
    o
}

/// What reading the workspace of a `qz test` found.
enum TestInputs {
    /// Stages 0 to 3 refused the design, the name checks of the test files included.
    Findings(Vec<ProgramFailure>),
    /// The test items of the selected program's test sources.
    Rows(Vec<quartzite_front::TestRow>),
    /// The selection of the program refused (a missing board carry, two programs).
    Load(LoadFailure),
    /// The command line or the workspace cannot be read (the verb is then refused as not built).
    Unreadable,
}

/// The refusals of stages 0 to 3 for `qz test`, which includes the name checks of the test files
/// (quartzite 28.4), else the test items to judge.
fn test_inputs(argv: &[String], cwd: &Path) -> TestInputs {
    // The verb is read as `check` to find `--workspace`; `test` takes the same flags.
    let mut swapped = argv.to_vec();
    let Some(at) = swapped.iter().position(|a| a == "test") else {
        return TestInputs::Unreadable;
    };
    "check".clone_into(&mut swapped[at]);
    let Ok(parsed) = parse_args(&swapped) else {
        return TestInputs::Unreadable;
    };
    let start = parsed
        .workspace
        .as_deref()
        .map_or_else(|| cwd.to_path_buf(), |w| cwd.join(w));
    let Ok(root) = find_root(&start) else {
        return TestInputs::Unreadable;
    };
    let Ok(loaded) = load_workspace(&root) else {
        return TestInputs::Unreadable;
    };
    let sel = match select_program(&loaded, None) {
        Ok(s) => s,
        Err(e) => return TestInputs::Load(e),
    };
    let policy = &loaded.manifest.policy;
    let ceilings = quartzite_front::Ceilings {
        waivers: policy.waivers,
        dep_waivers: policy.dep_waivers,
        retire_waivers: policy.retire_waivers,
        min_serials: policy.min_serials,
        retire_age_report_days: policy.retire_age_report_days,
        bench_scopes: bench_scopes(&loaded.manifest.bench_scopes),
    };
    let input = sel.input();
    match check_reporting(&input, &today_utc(), Some(&ceilings)) {
        Err(e) => TestInputs::Findings(vec![e]),
        Ok(_) => TestInputs::Rows(quartzite_front::read_tests(&source::test_sources(
            input.sources,
        ))),
    }
}

/// The `[bench_scopes]` of the manifest in the front's terms.
fn bench_scopes(
    declared: &[(String, magnetite::BenchScope)],
) -> Vec<(String, quartzite_front::BenchScope)> {
    declared
        .iter()
        .map(|(n, s)| {
            let s = match s {
                magnetite::BenchScope::Article => quartzite_front::BenchScope::Article,
                magnetite::BenchScope::Rig => quartzite_front::BenchScope::Rig,
            };
            (n.clone(), s)
        })
        .collect()
}

/// The outcome of a verb that is not built. `qz test` first refuses the names its test files use
/// (quartzite 28.4) when the design has any unresolved, then judges each test: the ones it cannot
/// execute are named and counted apart from the ones it ran (decision N14-L474).
fn unsupported_outcome(o: RunOutcome, form: String, argv: &[String], cwd: &Path) -> RunOutcome {
    let inputs = if form == "test" {
        test_inputs(argv, cwd)
    } else {
        TestInputs::Unreadable
    };
    match inputs {
        TestInputs::Load(e) => load_failed(o, e),
        TestInputs::Findings(failures) => failures.into_iter().fold(o, program_failed),
        TestInputs::Rows(rows) => {
            let run = judge(&rows);
            let mut defects = run.defects.into_iter();
            RunOutcome {
                diagnostics: run.diagnostics,
                defect: defects.next(),
                more_defects: defects.collect(),
                tests: Some(run.tally),
                waivers: run.waivers,
                ..o
            }
        }
        TestInputs::Unreadable => RunOutcome {
            defect: Some(Defect::Unsupported {
                form,
                at: None,
                what: None,
            }),
            ..o
        },
    }
}

/// The outcome of a command line that does not parse into a built verb.
fn refused(e: ArgFailure, argv: &[String], cwd: &Path) -> Printed {
    let o = outcome(verb_word(argv), None);
    let o = match e {
        ArgFailure::User(diagnostics) => RunOutcome { diagnostics, ..o },
        ArgFailure::Unsupported(form) => unsupported_outcome(o, form, argv, cwd),
    };
    Printed::Outcome(o, format_word(argv))
}

/// Parses the command line and runs its verb, inside the panic guard of [`run`].
fn run_guarded(argv: &[String], cwd: &Path) -> Printed {
    #[cfg(debug_assertions)]
    #[allow(clippy::manual_assert)] // a test hook, not an invariant
    if std::env::var_os("QZ_TEST_INJECT").is_some_and(|v| v == "panic") {
        panic!("injected by the test hook QZ_TEST_INJECT=panic");
    }
    let parsed = match parse_args(argv).map_err(|e| refused(e, argv, cwd)) {
        Ok(a) => a,
        Err(printed) => return printed,
    };
    let (verb, variant) = match parsed.verb {
        Verb::Version => {
            return Printed::Done(Rendered {
                stdout: format!("qz {} build=none\n", env!("CARGO_PKG_VERSION")).into_bytes(),
                stderr: Vec::new(),
                exit: ExitClass::Success,
            });
        }
        Verb::Check => ("check", None),
        Verb::Build { variant } => ("build", variant),
    };
    let start = parsed
        .workspace
        .as_deref()
        .map_or_else(|| cwd.to_path_buf(), |w| cwd.join(w));
    Printed::Outcome(
        run_verb(
            outcome(verb, variant.clone()),
            &start,
            variant.as_deref(),
            parsed.deny_unchecked,
        ),
        parsed.format,
    )
}

/// `check` or `build` from the directory `start`: find the root, load, select, run the stages,
/// and for `build` write the artifacts of N14-L422 through `lithos-io`. Nothing is written
/// unless every stage passed.
/// The host date in UTC, `YYYY-MM-DD`: the evaluation date of a run (lithos 10.1).
fn today_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    date_of(secs / 86_400)
}

/// The proleptic Gregorian date `days` after 1970-01-01.
fn date_of(days: u64) -> String {
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let (mut year, mut left) = (1970u64, days);
    while left >= 365 + u64::from(leap(year)) {
        left -= 365 + u64::from(leap(year));
        year += 1;
    }
    let lengths = [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 1;
    for len in lengths {
        if left < len {
            break;
        }
        left -= len;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", left + 1)
}

/// `M00129 unchecked_denied` for `--deny-unchecked` (N14-L502): the claims of the `unchecked
/// claims` line and, for a build, the checks of the `not a release input` list. `None` when the
/// run reports nothing unchecked. Fail closed: any item refuses.
fn denied(subject: &Symbol, claims: Option<&str>, release_input: &[&str]) -> Option<Diagnostic> {
    let mut items: Vec<String> = claims.map(claims::denied_item).into_iter().collect();
    items.extend(release_input.iter().map(|n| (*n).to_owned()));
    if items.is_empty() {
        return None;
    }
    Some(
        Diagnostic::new("M00129".parse().expect("a registered code"))
            .arg("subject", subject.as_str())
            .arg("items", items.join(", ")),
    )
}

/// Removes the published files `rels` under `root`; a file that is not there is already gone.
///
/// # Errors
/// The path and the host's text for the first removal the host refuses.
fn forget_artifacts(root: &Path, rels: &[String]) -> Result<(), (String, String)> {
    for rel in rels {
        let gone = std::fs::remove_file(root.join(rel));
        if let Err(e) = gone
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err((rel.clone(), e.to_string()));
        }
    }
    Ok(())
}

fn run_verb(
    o: RunOutcome,
    start: &Path,
    variant: Option<&str>,
    deny_unchecked: bool,
) -> RunOutcome {
    let root = match find_root(start) {
        Ok(r) => r,
        Err(e) => return load_failed(o, e),
    };
    let loaded = match load_workspace(&root) {
        Ok(l) => l,
        Err(e) => return load_failed(o, e),
    };
    let sel = match select_program(&loaded, variant) {
        Ok(s) => s,
        Err(e) => return load_failed(o, e),
    };
    let input = sel.input();
    let today = today_utc();
    let policy = &loaded.manifest.policy;
    let ceilings = quartzite_front::Ceilings {
        waivers: policy.waivers,
        dep_waivers: policy.dep_waivers,
        retire_waivers: policy.retire_waivers,
        min_serials: policy.min_serials,
        retire_age_report_days: policy.retire_age_report_days,
        bench_scopes: bench_scopes(&loaded.manifest.bench_scopes),
    };
    if o.verb == "check" {
        return match check_all_reporting(&input, &native_thumb(), thumb(), &today, Some(&ceilings))
        {
            Ok((g, mut diagnostics)) => {
                if deny_unchecked {
                    diagnostics.extend(denied(&sel.program, g.claims_line.as_deref(), &[]));
                }
                RunOutcome {
                    diagnostics,
                    ledger_line: Some(g.ledger_line),
                    unchecked: g.unchecked,
                    claims_line: g.claims_line,
                    ..o
                }
            }
            Err(all) => all.into_iter().fold(o, program_failed),
        };
    }
    let (built, reports) =
        match build_reporting(&input, &native_thumb(), thumb(), &today, Some(&ceilings)) {
            Ok(b) => b,
            Err(e) => return program_failed(o, e),
        };
    let o = RunOutcome {
        ledger_line: Some(built.ledger_line.clone()),
        unchecked: built.unchecked.clone(),
        claims_line: built.claims_line.clone(),
        self_check: Some(built.self_check),
        diagnostics: reports,
        ..o
    };
    let release_input = o.release_input();
    let denial = deny_unchecked
        .then(|| denied(&sel.program, built.claims_line.as_deref(), &release_input))
        .flatten();
    publish(o, &root, &built, (&sel.program, &sel.stem), denial)
}

/// The end of a build: under a denial nothing is written and the image an earlier build published
/// is removed (N14-L502); else the artifacts of N14-L422 are written as one set.
fn publish(
    mut o: RunOutcome,
    root: &Path,
    built: &Built,
    (program, stem): (&Symbol, &str),
    denial: Option<Diagnostic>,
) -> RunOutcome {
    let set = artifacts(built, program, stem);
    if let Some(d) = denial {
        o.diagnostics.push(d);
        let rels: Vec<String> = set.into_iter().map(|(rel, _)| rel).collect();
        o.io = forget_artifacts(root, &rels).err();
        return o;
    }
    let writer = Writer::new(root);
    // One set: every file is replaced, or none is (lithos 10.1, Outcomes without a code (2);
    // finding R7 of ~04Y1TJR).
    let paths: Vec<std::path::PathBuf> = set.iter().map(|(r, _)| r.into()).collect();
    let pairs: Vec<(&Path, &[u8])> = paths
        .iter()
        .zip(&set)
        .map(|(p, (_, b))| (p.as_path(), b.as_slice()))
        .collect();
    match writer.write_artifacts(&pairs) {
        Ok(refs) => {
            for ((rel, _), b) in set.into_iter().zip(refs) {
                o.written.push((rel, b.bytes, b.sha256.to_prefixed()));
            }
        }
        Err(IoError::Host { path, text }) => o.io = Some((path, text)),
        Err(IoError::Refused { rel, why }) => {
            o.defect = Some(Defect::Internal(format!(
                "the write of `{rel}` was refused: {why}"
            )));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_day_number_is_its_calendar_date() {
        for (days, date) in [
            (0, "1970-01-01"),
            (59, "1970-03-01"),
            (11_016, "2000-02-29"),
            (20_801, "2026-12-14"),
        ] {
            assert_eq!(super::date_of(days), date);
        }
    }
}
