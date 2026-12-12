//! `lithos-conformance`: lint and run conformance cases (lithos 11.11).
//!
//! ```text
//! lithos-conformance lint <dir>...
//! lithos-conformance run --lithos <path to lithos> <dir>...
//! ```
//!
//! Each `<dir>` is a case or a tree of cases. One line per case: `<outcome> <case>`, then one
//! indented line per reason. Exit 1 when any case fails or is invalid; `uncased` and `not_run`
//! cases are counted and printed, never passed. Exit 2 on a usage or I/O error.

mod log;

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lithos_conformance::runner::{Outcome, ProcessInvoker, find_cases, run_case};
use lithos_conformance::stanza::Stanza;

/// Usage text.
const USAGE: &str = "usage: lithos-conformance lint <dir>...\n       lithos-conformance run --lithos <path> <dir>...";

/// What to do with each case.
enum Mode {
    /// Parse and lint the stanza only.
    Lint,
    /// Run the case against this `lithos`.
    Run(PathBuf),
}

/// Lint one case: invalid or pass.
fn lint_case(case: &Path) -> Outcome {
    let parsed = std::fs::read_to_string(case.join("expect.toml"))
        .map_err(|e| format!("expect.toml: {e}"))
        .and_then(|text| Stanza::parse(&text));
    match parsed.map(|s| s.lint()) {
        Err(e) => Outcome::Invalid(vec![e]),
        Ok(errs) if errs.is_empty() => Outcome::Pass,
        Ok(errs) => Outcome::Invalid(errs),
    }
}

/// Parse the command line into a mode and the directories; `None` on a usage error.
fn parse_args(args: &[String]) -> Option<(Mode, &[String])> {
    let parsed = match args {
        [verb, dirs @ ..] if verb == "lint" => (Mode::Lint, dirs),
        [verb, flag, path, dirs @ ..] if verb == "run" && flag == "--lithos" => {
            (Mode::Run(PathBuf::from(path)), dirs)
        }
        _ => return None,
    };
    (!parsed.1.is_empty()).then_some(parsed)
}

/// Judge every case under `dirs` with `judge`, print each, and return the counts per label.
fn sweep(
    dirs: &[String],
    judge: &dyn Fn(&Path) -> Outcome,
) -> io::Result<BTreeMap<&'static str, usize>> {
    let mut counts = BTreeMap::new();
    for dir in dirs {
        for case in find_cases(Path::new(dir))? {
            let outcome = judge(&case);
            log::case(&case, &outcome)?;
            *counts.entry(outcome.label()).or_default() += 1;
        }
    }
    Ok(counts)
}

/// Parse the command line, run, print; the process exit code.
fn run(args: &[String]) -> io::Result<u8> {
    let Some((mode, dirs)) = parse_args(args) else {
        log::error(USAGE)?;
        return Ok(2);
    };
    let judge: Box<dyn Fn(&Path) -> Outcome> = match mode {
        Mode::Lint => Box::new(lint_case),
        Mode::Run(lithos) => Box::new(move |case| run_case(case, &lithos, &ProcessInvoker)),
    };
    let counts = sweep(dirs, judge.as_ref())?;
    let summary: Vec<String> = counts.iter().map(|(k, v)| format!("{k} {v}")).collect();
    log::totals(&if summary.is_empty() {
        "no cases".to_owned()
    } else {
        summary.join(", ")
    })?;
    let bad = counts.get("fail").unwrap_or(&0) + counts.get("invalid").unwrap_or(&0);
    Ok(u8::from(bad > 0))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(e) => match log::error(&format!("lithos-conformance: {e}")) {
            Ok(()) | Err(_) => ExitCode::from(2),
        },
    }
}
