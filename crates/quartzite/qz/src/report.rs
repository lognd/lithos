//! What a run prints and writes (`docs/notes/slice3_plan.md` sections 3.4, 3.5; decisions
//! N14-L422, N14-L423, N14-L426, N14-L427). Pure: the binary prints the bytes and writes the
//! artifacts through `lithos-io`.
//!
//! Package WP-A implements [`render`] and [`artifacts`]; this file is their frozen stub.

use regolith_diag::{Diagnostic, ExitClass, Registry, Span, Symbol};

use crate::cli::Format;
use crate::source::Built;

/// Every class 3 cause of a run, one shape (N14-L426).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Defect {
    /// A form this toolchain does not build, by name, at its place when it has one.
    Unsupported {
        /// The form.
        form: String,
        /// Its place.
        at: Option<Span>,
    },
    /// A broken invariant, a caught panic among them.
    Internal(String),
}

/// The outcome of one run, before it is printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    /// `check`, `build` or `version`.
    pub verb: &'static str,
    /// The variant or program selector, when one was named.
    pub selector: Option<String>,
    /// The diagnostics, in the order the stages raised them.
    pub diagnostics: Vec<Diagnostic>,
    /// The tool defect that stopped the run, if any.
    pub defect: Option<Defect>,
    /// A file the host would not read or write: `(path, host text)`, class 2 (N14-L427).
    pub io: Option<(String, String)>,
    /// The files written: workspace-relative path, bytes, `sha256:<hex>`.
    pub written: Vec<(String, u64, String)>,
    /// The `runtime:` line of the build, when stage 3 passed.
    pub ledger_line: Option<String>,
    /// The checks not run (N14-L423); printed on stderr when an image is written.
    pub unchecked: Vec<&'static str>,
}

/// The bytes of a run and its exit class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// Diagnostics and the summary, in the form asked for.
    pub stdout: Vec<u8>,
    /// Logs: a tool defect, an io failure, the not-checked block.
    pub stderr: Vec<u8>,
    /// The highest class raised.
    pub exit: ExitClass,
}

/// Prints an outcome: each diagnostic in the text or JSON form of lithos 10.1, one summary, the
/// defect line of N14-L426, the io line of N14-L427, the block of N14-L423.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn render(o: &RunOutcome, f: Format, r: &Registry) -> Rendered {
    let _ = (o, f, r);
    todo!("WP-A")
}

/// The artifacts of a build, workspace-relative path and bytes, under
/// `derived/quartzite/<program>/`: `<stem>.elf`, `<stem>.lir`, `<stem>.annotation.json` (N14-L422).
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn artifacts(b: &Built, program: &Symbol, stem: &str) -> Vec<(String, Vec<u8>)> {
    let _ = (b, program, stem);
    todo!("WP-A")
}
