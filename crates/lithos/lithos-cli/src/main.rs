//! `lithos` (crate `lithos-cli`, layer L7): the `lithos` binary.
//!
//! Specified by lithos 14.1 (task T19) and 10.1. All of the work is [`lithos_cli::run_os`]; this
//! file hands it the process and exits with the class [`lithos_cli::emit`] returns.

fn main() -> std::process::ExitCode {
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let r = lithos_cli::run_os(std::env::args_os().skip(1), &cwd);
    let exit = lithos_cli::emit(
        &r,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    );
    std::process::ExitCode::from(u8::try_from(exit).unwrap_or(3))
}
