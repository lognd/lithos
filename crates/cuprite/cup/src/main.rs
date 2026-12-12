//! `cup` (crate `cup`, layer L6): the cuprite compiler binary (`check`, `export`).
//!
//! Specified by lithos 14.1 (tasks T20, T45). Toolchain 0.1. No verb is implemented yet, so every
//! invocation exits 3 (tool defect class, lithos 10.1) without output instead of pretending to
//! work.

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(3)
}
