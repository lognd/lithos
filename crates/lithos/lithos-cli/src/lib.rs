//! `lithos` (crate `lithos-cli`, layer L7): the `lithos` binary: core verbs, `test --level sim`,
//! `identify`, the workspace join, release record.
//!
//! Specified by lithos 14.1 (task T19) and 10.1. Ticket LC2 builds the skeleton: the argument
//! grammar and global flags (`--format`, `--workspace`, `--version`), workspace discovery, the
//! exit classes of `lithos-protocol` (one table), the panic guard, and a named `not built` refusal
//! (class 3, never exit 0) for every verb. No verb is implemented yet. The CLI holds no numeric
//! type: every argument is text.

mod args;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use regolith_diag::{Code, Diagnostic, FixIt, Registry, render_json_line, render_text};

pub use args::{Args, Command, Format, parse_args};

/// The bytes a run prints and the class it exits with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// Standard output.
    pub stdout: Vec<u8>,
    /// Standard error.
    pub stderr: Vec<u8>,
    /// The exit class.
    pub exit: i32,
}

const DEFECT_NOTE: &str =
    "  = note: a defect or a limit of this toolchain, not an error in the workspace";
const LIMIT_NOTE: &str =
    "  = note: a limit of this toolchain build; the workspace may be valid as written";

fn code(s: &str) -> Code {
    s.parse()
        .unwrap_or_else(|e| unreachable!("{s} is a code literal: {e:?}"))
}

/// Prints `diagnostics` in `format`, then the one summary of `verb`; the exit is the highest
/// class among them (`lithos-protocol` table), raised to `floor`.
fn render(
    verb: &str,
    format: Format,
    diagnostics: &[Diagnostic],
    floor: i32,
    stderr: String,
) -> Rendered {
    let reg = Registry::builtin();
    let mut stdout = String::new();
    let mut defect = stderr;
    let mut exit = floor;
    let mut errors = 0u64;
    let mut codes = Vec::new();
    for d in diagnostics {
        let (Ok(text), Ok(line)) = (render_text(d, reg), render_json_line(d, reg)) else {
            // An unregistered code cannot print (CANON K13): a tool defect, never a bare code.
            let _ = writeln!(
                defect,
                "lithos: tool defect: a code the registry does not hold"
            );
            let _ = writeln!(defect, "{DEFECT_NOTE}");
            exit = exit.max(3);
            continue;
        };
        errors += 1;
        codes.push(d.code().to_string());
        match format {
            Format::Text => stdout.push_str(&text),
            Format::Json => {
                stdout.push_str(&line);
                stdout.push('\n');
            }
        }
    }
    exit = exit.max(lithos_protocol::exit::run_exit(
        codes.iter().map(String::as_str),
    ));
    match format {
        Format::Text => {
            let _ = writeln!(stdout, "{verb}: {errors} error, 0 report; exit {exit}");
        }
        Format::Json => {
            let _ = writeln!(
                stdout,
                "{{\"v\":1,\"summary\":true,\"verb\":\"{verb}\",\"selector\":null,\"counts\":{{\"error\":{errors},\"report\":0,\"proved\":0,\"graded\":0,\"unproved\":0,\"open_obligations\":0}},\"exit\":{exit}}}"
            );
        }
    }
    Rendered {
        stdout: stdout.into_bytes(),
        stderr: defect.into_bytes(),
        exit,
    }
}

/// `M00125 manifest_incomplete` for a missing `[workspace]` table, `span: null`.
fn no_workspace(what: String) -> Diagnostic {
    Diagnostic::new(code("M00125"))
        .arg("file", "lithos.toml")
        .arg("key", "[workspace]")
        .arg("line", "[workspace]")
        .note(what)
        .fixit(FixIt {
            text: "run inside the workspace, or name it with `--workspace <dir>`".to_owned(),
            replace: None,
        })
}

/// The directory holding a `lithos.toml` with a `[workspace]` table: `start` itself and then each
/// ancestor (the nearest wins). A manifest that is not readable TOML is refused, not skipped.
#[allow(clippy::result_large_err)] // one cold path; the diagnostic is printed at once
fn find_workspace(start: &Path, named: bool) -> Result<PathBuf, Diagnostic> {
    let mut dir = Some(start);
    while let Some(d) = dir {
        let manifest = d.join("lithos.toml");
        if manifest.is_file() {
            let text = std::fs::read_to_string(&manifest)
                .map_err(|e| no_workspace(format!("`lithos.toml` is not readable here: {e}")))?;
            let table: toml::Table = text.parse().map_err(|e: toml::de::Error| {
                no_workspace(format!("`lithos.toml` is not valid TOML: {}", e.message()))
            })?;
            if table.get("workspace").is_some_and(toml::Value::is_table) {
                return Ok(d.to_path_buf());
            }
        }
        // `--workspace <dir>` names the directory itself; it is not searched upward.
        dir = if named { None } else { d.parent() };
    }
    Err(no_workspace(format!(
        "no `lithos.toml` with a `[workspace]` table in or above `{}`",
        start.display()
    )))
}

/// Runs the grammar, the manifest check and the verb.
fn run_inner(argv: &[String], cwd: &Path) -> Rendered {
    #[cfg(debug_assertions)]
    #[allow(clippy::manual_assert)] // a test hook, not an invariant
    if std::env::var_os("LITHOS_TEST_INJECT").is_some_and(|v| v == "panic") {
        panic!("injected by the test hook LITHOS_TEST_INJECT=panic");
    }
    let format_word = || {
        argv.windows(2)
            .find(|w| w[0] == "--format")
            .map_or(Format::Text, |w| {
                if w[1] == "json" {
                    Format::Json
                } else {
                    Format::Text
                }
            })
    };
    let parsed = match parse_args(argv) {
        Ok(a) => a,
        Err(ds) => return render("lithos", format_word(), &ds, 0, String::new()),
    };
    let (verb, sub) = match &parsed.command {
        Command::Version => {
            return Rendered {
                stdout: format!("lithos {} build=none\n", env!("CARGO_PKG_VERSION")).into_bytes(),
                stderr: Vec::new(),
                exit: 0,
            };
        }
        Command::Verb { verb, sub, .. } => (verb.as_str(), sub.as_deref()),
    };
    // Every verb but `init` needs a workspace (decision N14-L424).
    if verb != "init" {
        let (start, named) = parsed
            .workspace
            .as_deref()
            .map_or_else(|| (cwd.to_path_buf(), false), |w| (cwd.join(w), true));
        if let Err(d) = find_workspace(&start, named) {
            return render(verb, parsed.format, &[d], 0, String::new());
        }
    }
    let shown = sub.map_or_else(|| verb.to_owned(), |s| format!("{verb} {s}"));
    let stderr = format!("lithos: not built: {shown}\n{LIMIT_NOTE}\n");
    render(verb, parsed.format, &[], 3, stderr)
}

/// Runs `f`; a panic inside is one tool-defect line and exit class 3, with no panic message
/// (lithos 10.1, Outcomes without a code).
pub fn guard<F>(f: F) -> Rendered
where
    F: FnOnce() -> Rendered + std::panic::UnwindSafe,
{
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(f);
    std::panic::set_hook(quiet);
    caught.unwrap_or_else(|p| {
        let text = p
            .downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "a panic without a message".to_owned());
        Rendered {
            stdout: Vec::new(),
            stderr: format!("lithos: tool defect: internal failure: {text}\n{DEFECT_NOTE}\n")
                .into_bytes(),
            exit: 3,
        }
    })
}

/// One invocation of the binary, everything but the process exit. Never panics outward.
pub fn run(argv: &[String], cwd: &Path) -> Rendered {
    guard(|| run_inner(argv, cwd))
}

/// A command line holding an argument that is not Unicode text: `M00104 argument_unresolved`,
/// class 1, printed in the text form (`shown` has each invalid unit replaced by U+FFFD).
pub fn not_unicode(shown: &str) -> Rendered {
    let ds = args::unresolved(
        format!("argument `{shown}` is not Unicode text"),
        "write the argument as Unicode text".to_owned(),
    );
    render("lithos", Format::Text, &ds, 0, String::new())
}
