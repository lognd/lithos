//! `lithos` (crate `lithos-cli`, layer L7): the `lithos` binary: core verbs, `test --level sim`, `identify`, the workspace join, release record.
//!
//! Specified by lithos 14.1 (task T19). Toolchain 0.1. No verb is implemented yet, so every
//! invocation exits 3 (tool defect class, lithos 10.1) without output instead of pretending to
//! work.

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(3)
}
