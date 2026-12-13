//! The command line of slice 3 (`docs/notes/slice3_plan.md` section 3.1; decisions N14-L421,
//! N14-L425, N14-L428). Pure: reads no file and no environment.
//!
//! Package WP-A implements [`parse_args`]; this file is its frozen stub.

use regolith_diag::Diagnostic;

/// The verb of one invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verb {
    /// `qz check`: stages 0 to 3; writes no file.
    Check,
    /// `qz build [<variant>]`: stages 0 to 9; writes the artifacts of N14-L422.
    Build {
        /// The variant named, if any.
        variant: Option<String>,
    },
    /// `qz --version` (N14-L425).
    Version,
}

/// `--format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// The text form of lithos 10.1 (the default).
    Text,
    /// `--format json`: one object per diagnostic, then one summary.
    Json,
}

/// One parsed invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The verb.
    pub verb: Verb,
    /// The output form.
    pub format: Format,
    /// `--workspace <dir>`, as written.
    pub workspace: Option<String>,
}

/// Why a command line was not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgFailure {
    /// Outside the 10.1 grammar: `M00104 argument_unresolved`, class 1, `span: null` (N14-L421).
    User(Vec<Diagnostic>),
    /// In the 10.1 grammar and not built by this toolchain (`--release`, `--depfile`, `--format
    /// records`, `flash`, ...): a tool defect of class 3 naming it.
    Unsupported(String),
}

/// Parses `argv` (without the binary name).
///
/// # Errors
/// [`ArgFailure::User`] for an argument outside the grammar; [`ArgFailure::Unsupported`] for a
/// verb or flag of the grammar the slice does not build.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn parse_args(argv: &[String]) -> Result<Args, ArgFailure> {
    let _ = argv;
    todo!("WP-A")
}
