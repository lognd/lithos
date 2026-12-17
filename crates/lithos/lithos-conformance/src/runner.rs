//! Running one case (lithos 11.11, Runner rule and the `build` row of the schema).
//!
//! The runner copies the case to a scratch directory outside the corpus, runs the `build` line
//! (if any) in the scratch case root, then `lithos <verb> --format json <args>` in `refuse/` and
//! in `accept/`, each in the case environment: every variable cleared except `PATH` (the `bin/`
//! directory of the install under test, then the runner's own `PATH`) and `LITHOS` (the path of
//! that install's `lithos`). It executes nothing from the case directory itself.
//!
//! Implemented: diagnostic and differential cases. Every other kind, a stub, and a case whose fixtures this
//! runner cannot yet prepare (the short carry forms, which need `.lart` expansion; a store
//! fixture, whose hand-over flag the spec does not name) are reported as not run, never passed.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::differential::{plan_for_case, run_differential};
use crate::judge::{RunOutput, judge_diagnostic};
use crate::stanza::{Build, Kind, Stanza, Status};
use crate::stream::parse_stream;

/// One process to run: program, arguments, working directory and the whole environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// The program (a path, or a name resolved through the invocation's `PATH`).
    pub program: PathBuf,
    /// Arguments after the program.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: PathBuf,
    /// The complete environment; nothing is inherited.
    pub env: Vec<(String, OsString)>,
}

/// What a process returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raw {
    /// Exit code; `None` when the process was killed by a signal.
    pub exit: Option<i32>,
    /// Captured stdout.
    pub stdout: Vec<u8>,
}

/// Runs processes; the seam between the runner and the operating system.
pub trait Invoker {
    /// Run one invocation to completion.
    ///
    /// # Errors
    /// The process could not be started or waited for.
    fn invoke(&self, inv: &Invocation) -> io::Result<Raw>;
}

/// The real invoker: a child process with exactly the invocation's environment, stdin closed,
/// stdout captured and stderr (logs) discarded.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessInvoker;

impl Invoker for ProcessInvoker {
    fn invoke(&self, inv: &Invocation) -> io::Result<Raw> {
        let out = Command::new(&inv.program)
            .args(&inv.args)
            .current_dir(&inv.cwd)
            .env_clear()
            .envs(inv.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()?;
        Ok(Raw {
            exit: out.status.code(),
            stdout: out.stdout,
        })
    }
}

/// The outcome of one case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Every rule held.
    Pass,
    /// At least one rule failed; one message per failure.
    Fail(Vec<String>),
    /// A stub: reported as `uncased`, never run and never a pass.
    Uncased(String),
    /// A case this runner cannot run yet; never a pass.
    NotRun(String),
    /// The stanza does not parse or fails the stanza lint.
    Invalid(Vec<String>),
}

impl Outcome {
    /// The one-word label of the outcome.
    pub fn label(&self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fail(_) => "fail",
            Outcome::Uncased(_) => "uncased",
            Outcome::NotRun(_) => "not_run",
            Outcome::Invalid(_) => "invalid",
        }
    }
}

/// A scratch directory under the system temporary directory, removed when dropped.
#[derive(Debug)]
pub struct Scratch {
    path: PathBuf,
}

impl Scratch {
    /// Create a fresh, empty scratch directory.
    ///
    /// # Errors
    /// The directory cannot be created.
    pub fn new() -> io::Result<Scratch> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        // Uniqueness: process id and a per-process counter; `create_dir` refuses a leftover.
        let path =
            std::env::temp_dir().join(format!("lithos-conformance-{}-{n}", std::process::id()));
        if path.exists() {
            fs::remove_dir_all(&path)?;
        }
        fs::create_dir(&path)?;
        Ok(Scratch { path })
    }

    /// The directory.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Best effort: Drop cannot report, and a scratch directory left behind holds only a
        // copy of the corpus; the next run with the same name removes it first.
        fs::remove_dir_all(&self.path).ok();
    }
}

/// Every directory and file under `from`, relative to it, directories first in walk order.
fn list_tree(from: &Path) -> io::Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let (mut dirs, mut files) = (Vec::new(), Vec::new());
    let mut pending = vec![PathBuf::new()];
    while let Some(rel) = pending.pop() {
        for entry in fs::read_dir(from.join(&rel))? {
            let entry = entry?;
            let child = rel.join(entry.file_name());
            let is_dir = entry.file_type()?.is_dir();
            let bucket = if is_dir { &mut dirs } else { &mut files };
            bucket.push(child.clone());
            pending.extend(is_dir.then_some(child));
        }
    }
    Ok((dirs, files))
}

/// Copy `from` into `to` recursively: list first, then create every directory, then copy.
pub(crate) fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    let (dirs, files) = list_tree(from)?;
    fs::create_dir_all(to)?;
    for d in &dirs {
        fs::create_dir_all(to.join(d))?;
    }
    for f in &files {
        fs::copy(from.join(f), to.join(f))?;
    }
    Ok(())
}

/// The case environment: `PATH` = the install's `bin/` then the runner's `PATH`, and `LITHOS`.
fn case_env(lithos: &Path) -> Vec<(String, OsString)> {
    let mut dirs: Vec<PathBuf> = lithos.parent().map(Path::to_path_buf).into_iter().collect();
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    let path = std::env::join_paths(dirs).unwrap_or_default();
    vec![
        ("PATH".to_owned(), path),
        ("LITHOS".to_owned(), lithos.as_os_str().to_owned()),
    ]
}

/// Why the workspace `side` cannot be run yet, if it holds a fixture form this runner lacks.
fn unsupported_fixture(side: &Path) -> Option<String> {
    let carries = side.join("carries");
    if carries.join("carries.toml").is_file() {
        return Some(
            "carries.toml fixtures need .lart expansion (regolith-carry), not implemented"
                .to_owned(),
        );
    }
    if let Ok(entries) = fs::read_dir(&carries) {
        let has_json = entries
            .filter_map(Result::ok)
            .any(|e| e.path().extension().is_some_and(|x| x == "json"));
        if has_json {
            return Some(
                "json carry fixtures need .lart expansion (regolith-carry), not implemented"
                    .to_owned(),
            );
        }
    }
    if side.join("store").is_dir() {
        return Some(
            "store fixtures: the spec names no flag that hands the file:// store to lithos"
                .to_owned(),
        );
    }
    None
}

/// Run `lithos` in one side of the scratch copy and parse its stream.
fn run_side(
    invoker: &dyn Invoker,
    lithos: &Path,
    args: &[String],
    cwd: PathBuf,
    env: &[(String, OsString)],
) -> Result<RunOutput, String> {
    let side = cwd
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let inv = Invocation {
        program: lithos.to_path_buf(),
        args: args.to_vec(),
        cwd,
        env: env.to_vec(),
    };
    let raw = invoker
        .invoke(&inv)
        .map_err(|e| format!("{side}: could not run lithos: {e}"))?;
    let exit = raw
        .exit
        .ok_or_else(|| format!("{side}: lithos was killed by a signal"))?;
    let records =
        parse_stream(&raw.stdout).map_err(|e| format!("{side}: bad record stream: {e}"))?;
    Ok(RunOutput { exit, records })
}

/// Lint one case: invalid or pass.
pub fn lint_case(case: &Path) -> Outcome {
    let parsed = std::fs::read_to_string(case.join("expect.toml"))
        .map_err(|e| format!("expect.toml: {e}"))
        .and_then(|text| Stanza::parse(&text));
    match parsed.map(|s| s.lint()) {
        Err(e) => Outcome::Invalid(vec![e]),
        Ok(errs) if errs.is_empty() => Outcome::Pass,
        Ok(errs) => Outcome::Invalid(errs),
    }
}

/// The outcome of a `differential` case: the plan of the build, then the byte-compare.
fn differential_outcome(
    case: &Path,
    stanza: &Stanza,
    lithos: &Path,
    invoker: &dyn Invoker,
) -> Outcome {
    let per_member = matches!(stanza.build, Some(Build::PerMember(_)));
    plan_for_case(
        case,
        stanza.edit.as_deref(),
        stanza.run.as_ref().map(|r| r.verb.as_str()),
        per_member,
        lithos,
    )
    .map_or_else(Outcome::NotRun, |plan| {
        run_differential(case, &plan, &case_env(lithos), invoker)
    })
}

/// Run one case directory against the install whose `lithos` binary is `lithos`.
pub fn run_case(case: &Path, lithos: &Path, invoker: &dyn Invoker) -> Outcome {
    let text = match fs::read_to_string(case.join("expect.toml")) {
        Ok(t) => t,
        Err(e) => return Outcome::Invalid(vec![format!("expect.toml: {e}")]),
    };
    let stanza = match Stanza::parse(&text) {
        Ok(s) => s,
        Err(e) => return Outcome::Invalid(vec![e]),
    };
    let lint = stanza.lint();
    if !lint.is_empty() {
        return Outcome::Invalid(lint);
    }
    if stanza.status == Status::Stub {
        return Outcome::Uncased(format!(
            "{} {} is a stub",
            stanza.code.as_deref().unwrap_or("(no code)"),
            stanza.slug.as_deref().unwrap_or_default()
        ));
    }
    let by_kind: KindRunner = match stanza.kind {
        Kind::Differential => differential_outcome,
        Kind::Diagnostic => diagnostic_outcome,
        _ => unimplemented_outcome,
    };
    by_kind(case, &stanza, lithos, invoker)
}

/// A runner of one kind of case.
type KindRunner = fn(&Path, &Stanza, &Path, &dyn Invoker) -> Outcome;

/// A kind this runner does not implement.
fn unimplemented_outcome(
    _case: &Path,
    stanza: &Stanza,
    _lithos: &Path,
    _invoker: &dyn Invoker,
) -> Outcome {
    Outcome::NotRun(format!(
        "kind `{}` is not implemented by this runner",
        stanza.kind.as_str()
    ))
}

/// The outcome of a `diagnostic` case: the refuse side and the accept side.
fn diagnostic_outcome(
    case: &Path,
    stanza: &Stanza,
    lithos: &Path,
    invoker: &dyn Invoker,
) -> Outcome {
    for side in ["refuse", "accept"] {
        if let Some(why) = unsupported_fixture(&case.join(side)) {
            return Outcome::NotRun(format!("{side}: {why}"));
        }
    }

    let scratch = match Scratch::new() {
        Ok(d) => d,
        Err(e) => return Outcome::Fail(vec![format!("scratch directory: {e}")]),
    };
    let root = scratch.path().join("case");
    if let Err(e) = copy_tree(case, &root) {
        return Outcome::Fail(vec![format!("copying the case to scratch: {e}")]);
    }
    let env = case_env(lithos);

    match &stanza.build {
        None => {}
        Some(Build::PerMember(_)) => {
            return Outcome::NotRun(
                "a per-member `build` table belongs to differential cases".to_owned(),
            );
        }
        Some(Build::Line(command)) => {
            let mut words = command
                .split(' ')
                .filter(|w| !w.is_empty())
                .map(str::to_owned);
            let Some(program) = words.next() else {
                return Outcome::Fail(vec!["`build` is empty".to_owned()]);
            };
            let inv = Invocation {
                program: PathBuf::from(program),
                args: words.collect(),
                cwd: root.clone(),
                env: env.clone(),
            };
            match invoker.invoke(&inv) {
                Ok(Raw { exit: Some(0), .. }) => {}
                Ok(raw) => {
                    return Outcome::Fail(vec![format!("build `{command}` exited {:?}", raw.exit)]);
                }
                Err(e) => return Outcome::Fail(vec![format!("build `{command}`: {e}")]),
            }
        }
    }

    let verb = stanza.verb.as_deref().unwrap_or("check");
    let mut args: Vec<String> = verb.split_whitespace().map(str::to_owned).collect();
    args.extend(["--format".to_owned(), "json".to_owned()]);
    args.extend(stanza.args.iter().cloned());

    let refuse = run_side(invoker, lithos, &args, root.join("refuse"), &env);
    let accept = run_side(invoker, lithos, &args, root.join("accept"), &env);
    match (refuse, accept) {
        (Ok(r), Ok(a)) => {
            let fails = judge_diagnostic(stanza, &r, &a);
            if fails.is_empty() {
                Outcome::Pass
            } else {
                Outcome::Fail(fails)
            }
        }
        (r, a) => Outcome::Fail(r.err().into_iter().chain(a.err()).collect()),
    }
}

/// Every case directory under `root` (a directory holding `expect.toml`), sorted. Directories
/// whose name starts with `_` (shared fixtures) or `.` are never cases and are not entered.
///
/// # Errors
/// A directory that cannot be read.
pub fn find_cases(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    walk(root, &mut out)?;
    out.sort();
    Ok(out)
}

/// Collect the cases under `dir`.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if dir.join("expect.toml").is_file() {
        out.push(dir.to_path_buf());
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let skip = name.to_string_lossy().starts_with(['_', '.']);
        if !skip && entry.file_type()?.is_dir() {
            walk(&entry.path(), out)?;
        }
    }
    Ok(())
}
