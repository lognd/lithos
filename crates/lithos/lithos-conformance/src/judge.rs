//! The diagnostic-case pass rule.

use crate::stanza::Stanza;
use crate::stream::Record;

/// One run: its exit code and records.
#[derive(Debug, Clone, PartialEq)]
pub struct RunOutput {
    /// Exit code.
    pub exit: i32,
    /// Records.
    pub records: Vec<Record>,
}

/// The failures of a diagnostic case; empty when it passes.
pub fn judge_diagnostic(stanza: &Stanza, refuse: &RunOutput, accept: &RunOutput) -> Vec<String> {
    todo!("{stanza:?}{refuse:?}{accept:?}")
}
