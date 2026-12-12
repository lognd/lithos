//! `feldspar-stats` (crate `feldspar-stats`, layer L6): the producer pack answering `feldspar.stats.fit` (`Fit@1`, for `lithos identify`).
//!
//! Specified by lithos 14.1 (task T29). Toolchain 0.1. No verb is implemented yet, so every
//! invocation exits 3 (tool defect class, lithos 10.1) without output instead of pretending to
//! work.

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(3)
}
