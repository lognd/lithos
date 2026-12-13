//! `qz` (crate `qz`, layer L6): the quartzite compiler binary.
//!
//! Specified by lithos 14.1 (tasks T21, T22, T23) and 10.1 (Per-compiler surface). Slice 3 builds
//! `check`, `build` and `--version` (`docs/notes/slice3_plan.md` section 3.1); every other verb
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
    let mut exit = r.exit.code();
    let printed = std::io::stdout()
        .lock()
        .write_all(&r.stdout)
        .and_then(|()| std::io::stdout().lock().flush());
    let _ = std::io::stderr().lock().write_all(&r.stderr);
    if let Err(e) = printed {
        // Lithos 10.1 (N14-L427): an output the host will not write is class 2.
        let _ = writeln!(std::io::stderr().lock(), "qz: io: <stdout>: {e}");
        exit = exit.max(2);
    }
    std::process::ExitCode::from(u8::try_from(exit).unwrap_or(3))
}
