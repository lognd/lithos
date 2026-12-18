//! `lithos-protocol` (layer L0): JSON schemas and serde types for the record stream, the producer
//! request and response, the cosim wire frames; every object carries `"v"`.
//!
//! Specified by lithos 14.1 (interface contracts IC-RECORDS, IC-PRODUCER, IC-COSIM, task T16);
//! its only dependency is serde (lithos 14.2.2). Toolchain 0.1. Implemented so far: the objects
//! of `--format json` (lithos 10.1, Machine output, decision Q160) that the conformance runner
//! reads: [`Diagnostic`], [`Summary`], [`Verdict`].

pub mod exit;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The record stream version every object carries as `"v"` (lithos 14.6.1).
pub const STREAM_VERSION: u32 = 1;

/// A diagnostic level: `off | report | error`, never `warn` (IC-DIAG).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Switched off: printed nowhere, counted nowhere.
    Off,
    /// Reported; does not refuse a plain `check`.
    Report,
    /// Refuses.
    Error,
}

/// A source span, 1-based (lithos 10.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// Path of the file, relative to the workspace root.
    pub file: String,
    /// Start line.
    pub line: u32,
    /// Start column.
    pub col: u32,
    /// End line.
    pub end_line: u32,
    /// End column.
    pub end_col: u32,
}

/// The machine-applicable part of a fix-it. lithos 10.1 and 13.11 print different members
/// (`with` against `end_line`), so every member past `line` and `col` is optional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replace {
    /// Start line.
    pub line: u32,
    /// Start column.
    pub col: u32,
    /// End line, when printed.
    #[serde(default)]
    pub end_line: Option<u32>,
    /// End column, when printed.
    #[serde(default)]
    pub end_col: Option<u32>,
    /// Replacement text, when printed.
    #[serde(default)]
    pub with: Option<String>,
}

/// A fix-it: its text and, when machine-applicable, the replacement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixIt {
    /// The fix-it as printed.
    pub text: String,
    /// Present when the fix is machine-applicable.
    #[serde(default)]
    pub replace: Option<Replace>,
}

/// The diagnostic object of `--format json` (lithos 10.1; IC-DIAG `render_json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Stream version.
    pub v: u32,
    /// The code, a letter and five digits.
    pub code: String,
    /// The registered slug.
    pub slug: String,
    /// The level.
    pub severity: Severity,
    /// The primary span, or `null`.
    pub span: Option<Span>,
    /// The rendered message.
    pub message: String,
    /// The fix-it, or `null`.
    pub fixit: Option<FixIt>,
    /// Notes.
    #[serde(default)]
    pub notes: Vec<String>,
    /// The reason of `R26341 ledger_not_released` (decision Q127).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The emitter the conformance runner compares with a case's `emitter` (lithos 11.11). Not a
    /// field of the lithos 10.1 table: read when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emitter: Option<String>,
    /// The structured witness fields, values as the printer renders them (lithos 11.11). Not a
    /// field of the lithos 10.1 table: read when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness: Option<BTreeMap<String, String>>,
}

/// The counts of a summary object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Diagnostics at level error.
    pub error: u64,
    /// Diagnostics at level report.
    pub report: u64,
    /// Proved rows.
    pub proved: u64,
    /// Graded rows.
    pub graded: u64,
    /// Unproved rows.
    pub unproved: u64,
    /// Open obligations.
    pub open_obligations: u64,
}

/// The one summary object of a run (lithos 10.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    /// Stream version.
    pub v: u32,
    /// Always `true`; the key that marks the object.
    pub summary: bool,
    /// The verb that ran.
    pub verb: String,
    /// The selector, or `null`.
    pub selector: Option<String>,
    /// The counts.
    pub counts: Counts,
    /// The exit code of the run.
    pub exit: i32,
}

/// A test verdict object (lithos 10.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    /// Stream version.
    pub v: u32,
    /// `pass | fail(<reason>) | incomplete(<reason>)`.
    pub verdict: String,
    /// The test name.
    pub test: String,
    /// `sim | twin | bench`.
    pub level: String,
    /// The backend.
    pub backend: String,
    /// The `TestResult@2` id (CANON K1).
    pub subject: String,
    /// The run index.
    pub run: u64,
}
