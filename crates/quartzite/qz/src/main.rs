//! `qz` (crate `qz`, layer L6): the quartzite compiler binary (`check`, `build`, `test`, `flash`).
//!
//! Specified by lithos 14.1 (tasks T21, T22, T23). Toolchain 0.1. No verb is implemented yet, so every
//! invocation refuses with exit 3 (tool defect class, lithos 10.1) instead of pretending to work.

use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut err = std::io::stderr().lock();
    // Best effort: there is nowhere else to report a failed write to stderr.
    let _ = writeln!(
        err,
        "qz {}: not implemented yet (toolchain 0.1 scaffold)",
        env!("CARGO_PKG_VERSION")
    );
    ExitCode::from(3)
}
