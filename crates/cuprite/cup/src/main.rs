//! `cup` (crate `cup`, layer L6): the cuprite compiler binary (`check`, `export`).
//!
//! Specified by lithos 14.1 (tasks T20, T45) and 10.1. Built today: `cup check [<board>]`,
//! which forms each board's `BoardNetlist@1` and publishes it under `.lithos/run/<member>/`
//! (lithos 10.1, Publish). It runs no electrical rule and says so. Every other verb, and every
//! construct the netlist is not built from, is refused by name with exit class 3.

mod check;
mod erc_report;

use std::io::Write;

fn main() -> std::process::ExitCode {
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let run = check::run(&argv, &cwd);
    // A diagnostic that cannot be delivered must never pass as a clean run.
    let stderr_sent = std::io::stderr().lock().write_all(run.stderr.as_bytes());
    let printed = std::io::stdout()
        .lock()
        .write_all(run.stdout.as_bytes())
        .and_then(|()| std::io::stdout().lock().flush());
    let mut exit = run
        .exit
        .code()
        .max(failed_io(&stderr_sent))
        .max(failed_io(&printed));
    if let Err(e) = printed {
        // Last resort: stderr is the only channel left; if it fails too, the exit code
        // (>= 2 from `failed_io` above) is the sole signal and nothing further can be reported.
        let report = writeln!(std::io::stderr().lock(), "cup: io: <stdout>: {e}");
        exit = exit.max(failed_io(&report));
    }
    std::process::ExitCode::from(u8::try_from(exit).unwrap_or(3))
}

/// The infrastructure exit code (2) when a write failed, else 0.
fn failed_io(result: &std::io::Result<()>) -> i32 {
    if result.is_err() { 2 } else { 0 }
}
