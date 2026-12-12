//! `qz` (crate `qz`, layer L6): the quartzite compiler binary (`check`, `build`, `test`, `flash`).
//!
//! Specified by lithos 14.1 (tasks T21, T22, T23). Toolchain 0.1. No verb is implemented yet, so every
//! invocation exits 3 (tool defect class, lithos 10.1) without output instead of pretending to
//! work.

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(3)
}
