//! `lithos-sim` (crate `lithos-sim`, layer L6): the event kernel, cosim master, shrinker, `host` backend, `TestResult@2`, `Trace@1`.
//!
//! Specified by lithos 14.1 (task T24). Toolchain 0.1. No verb is implemented yet, so every
//! invocation exits 3 (tool defect class, lithos 10.1) without output instead of pretending to
//! work.

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(3)
}
