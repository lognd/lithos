//! Running a case.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

/// One process to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// Program.
    pub program: PathBuf,
    /// Arguments.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: PathBuf,
    /// The whole environment.
    pub env: Vec<(String, OsString)>,
}

/// What a process returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raw {
    /// Exit code; `None` when killed by a signal.
    pub exit: Option<i32>,
    /// Stdout.
    pub stdout: Vec<u8>,
}

/// Runs processes.
pub trait Invoker {
    /// Run one invocation.
    ///
    /// # Errors
    /// The process could not be started.
    fn invoke(&self, inv: &Invocation) -> io::Result<Raw>;
}

/// The outcome of one case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Passed.
    Pass,
    /// Failed.
    Fail(Vec<String>),
    /// Stub.
    Uncased(String),
    /// Not run.
    NotRun(String),
    /// Bad stanza.
    Invalid(Vec<String>),
}

/// Run one case.
pub fn run_case(case: &Path, lithos: &Path, invoker: &dyn Invoker) -> Outcome {
    todo!("{case:?}{lithos:?}{}", invoker.invoke(&Invocation { program: PathBuf::new(), args: vec![], cwd: PathBuf::new(), env: vec![] }).is_ok())
}

/// Find cases.
///
/// # Errors
/// Unreadable directory.
pub fn find_cases(root: &Path) -> io::Result<Vec<PathBuf>> {
    todo!("{root:?}")
}
