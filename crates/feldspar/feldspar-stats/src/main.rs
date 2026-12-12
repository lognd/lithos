//! `feldspar-stats` (crate `feldspar-stats`, layer L6): the producer pack answering `feldspar.stats.fit` (`Fit@1`, for `lithos identify`).
//!
//! Specified by lithos 14.1 (task T29). Toolchain 0.1. No verb is implemented yet, so every
//! invocation refuses with exit 3 (tool defect class, lithos 10.1) instead of pretending to work.

use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut err = std::io::stderr().lock();
    // Best effort: there is nowhere else to report a failed write to stderr.
    let _ = writeln!(
        err,
        "feldspar-stats {}: not implemented yet (toolchain 0.1 scaffold)",
        env!("CARGO_PKG_VERSION")
    );
    ExitCode::from(3)
}
