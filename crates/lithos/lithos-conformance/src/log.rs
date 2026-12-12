//! The output layer of the `lithos-conformance` binary: the one module that writes to stdout
//! (the per-case report, which is the tool's product) and stderr (usage and errors).

use std::io::{self, Write as _};
use std::path::Path;

use lithos_conformance::runner::Outcome;

/// Print one case line, then one indented line per reason.
///
/// # Errors
/// Stdout cannot be written.
pub(crate) fn case(case: &Path, outcome: &Outcome) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{} {}", outcome.label(), case.display())?;
    let reasons: Vec<&String> = match outcome {
        Outcome::Pass => Vec::new(),
        Outcome::Fail(r) | Outcome::Invalid(r) => r.iter().collect(),
        Outcome::Uncased(r) | Outcome::NotRun(r) => vec![r],
    };
    for r in reasons {
        writeln!(out, "  {r}")?;
    }
    Ok(())
}

/// Print the closing totals line.
///
/// # Errors
/// Stdout cannot be written.
pub(crate) fn totals(summary: &str) -> io::Result<()> {
    writeln!(io::stdout().lock(), "total: {summary}")
}

/// Print a message on stderr; a failure to do so is returned to the caller.
///
/// # Errors
/// Stderr cannot be written.
pub(crate) fn error(message: &str) -> io::Result<()> {
    writeln!(io::stderr().lock(), "{message}")
}
