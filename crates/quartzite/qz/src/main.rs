//! `qz` (crate `qz`, layer L6): the quartzite compiler binary.
//!
//! Specified by lithos 14.1 (tasks T21, T22, T23) and 10.1 (Per-compiler surface). Slice 3 builds
//! `check`, `build` and `--version` (the slice 3 plan section 3.1); every other verb
//! and flag of the 10.1 grammar is refused by name as a tool defect, exit class 3. All of the
//! work is [`qz::run`]; this file prints its bytes and exits with its class.

use std::io::Write;

fn main() -> std::process::ExitCode {
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    // `args_os`: `std::env::args` panics on an argument that is not Unicode (finding C1).
    let r = match std::env::args_os()
        .skip(1)
        .map(std::ffi::OsString::into_string)
        .collect::<Result<Vec<String>, _>>()
    {
        Ok(argv) => qz::run(&argv, &cwd),
        Err(bad) => qz::not_unicode(&bad.to_string_lossy()),
    };
    // A diagnostic that cannot be delivered must never pass as a clean run.
    let stderr_sent = std::io::stderr().lock().write_all(&r.stderr);
    let printed = std::io::stdout()
        .lock()
        .write_all(&r.stdout)
        .and_then(|()| std::io::stdout().lock().flush());
    let mut exit = r
        .exit
        .code()
        .max(failed_io(&stderr_sent))
        .max(failed_io(&printed));
    if let Err(e) = printed {
        // Lithos 10.1 (N14-L427): an output the host will not write is class 2. Last resort:
        // stderr is the only channel left; if it fails too, the exit code (>= 2 from
        // `failed_io` above) is the sole signal and nothing further can be reported.
        let report = writeln!(std::io::stderr().lock(), "qz: io: <stdout>: {e}");
        exit = exit.max(failed_io(&report));
    }
    std::process::ExitCode::from(u8::try_from(exit).unwrap_or(3))
}

/// The infrastructure exit code (2) when a write failed, else 0.
fn failed_io(result: &std::io::Result<()>) -> i32 {
    if result.is_err() { 2 } else { 0 }
}
