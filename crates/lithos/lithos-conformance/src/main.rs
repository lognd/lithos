//! `lithos-conformance`: lint and run conformance cases (lithos 11.11).
//!
//! ```text
//! lithos-conformance lint <dir>...
//! lithos-conformance run --lithos <path to lithos> <dir>...
//! ```
//!
//! Each `<dir>` is a case or a tree of cases. One line per case: `<outcome> <case>`, then one
//! indented line per reason. Exit 1 when any case fails or is invalid; `uncased` and `not_run`
//! cases are counted and printed, never passed.

use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lithos_conformance::runner::{Outcome, ProcessInvoker, find_cases, run_case};
use lithos_conformance::stanza::Stanza;

/// Usage text.
const USAGE: &str = "usage: lithos-conformance lint <dir>...\n       lithos-conformance run --lithos <path> <dir>...";

/// Lint one case: invalid or pass.
fn lint_case(case: &Path) -> Outcome {
    match std::fs::read_to_string(case.join("expect.toml")) {
        Err(e) => Outcome::Invalid(vec![format!("expect.toml: {e}")]),
        Ok(text) => match Stanza::parse(&text) {
            Err(e) => Outcome::Invalid(vec![e]),
            Ok(s) => {
                let errs = s.lint();
                if errs.is_empty() {
                    Outcome::Pass
                } else {
                    Outcome::Invalid(errs)
                }
            }
        },
    }
}

/// Print one outcome.
fn report(out: &mut impl io::Write, case: &Path, outcome: &Outcome) -> io::Result<()> {
    writeln!(
        out,
        "{} {}",
        outcome.label(),
        case.to_string_lossy().replace('\\', "/")
    )?;
    let reasons: Vec<String> = match outcome {
        Outcome::Pass => Vec::new(),
        Outcome::Fail(r) | Outcome::Invalid(r) => r.clone(),
        Outcome::Uncased(r) | Outcome::NotRun(r) => vec![r.clone()],
    };
    for r in reasons {
        writeln!(out, "  {r}")?;
    }
    Ok(())
}

/// Parse the command line, run, print; the process exit code.
fn run(args: &[String]) -> io::Result<u8> {
    let mut out = io::stdout().lock();
    let Some((verb, rest)) = args.split_first() else {
        writeln!(io::stderr(), "{USAGE}")?;
        return Ok(2);
    };
    let verb = verb.as_str();
    let (lithos, dirs): (Option<PathBuf>, &[String]) = match (verb, rest) {
        ("lint", dirs) => (None, dirs),
        ("run", [flag, path, dirs @ ..]) if flag == "--lithos" => (Some(PathBuf::from(path)), dirs),
        _ => {
            writeln!(io::stderr(), "{USAGE}")?;
            return Ok(2);
        }
    };
    if dirs.is_empty() {
        writeln!(io::stderr(), "{USAGE}")?;
        return Ok(2);
    }
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for dir in dirs {
        for case in find_cases(Path::new(dir))? {
            let outcome = match &lithos {
                None => lint_case(&case),
                Some(l) => run_case(&case, l, &ProcessInvoker),
            };
            report(&mut out, &case, &outcome)?;
            *counts.entry(outcome.label()).or_default() += 1;
        }
    }
    let summary: Vec<String> = counts.iter().map(|(k, v)| format!("{k} {v}")).collect();
    writeln!(
        out,
        "total: {}",
        if summary.is_empty() {
            "no cases".to_owned()
        } else {
            summary.join(", ")
        }
    )?;
    let bad =
        counts.get("fail").copied().unwrap_or(0) + counts.get("invalid").copied().unwrap_or(0);
    Ok(u8::from(bad > 0))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            // Best effort: stderr is the only channel left.
            let _ = writeln!(io::stderr(), "lithos-conformance: {e}");
            ExitCode::from(2)
        }
    }
}
