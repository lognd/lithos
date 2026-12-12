//! Stage-1 diagnostics of the syntax pass, printed `<code> <slug>` (CANON K30).
//!
//! A local value type until `regolith-diag` exposes its diagnostic object (IC-DIAG); the
//! front end converts it there.

use std::fmt;

use crate::pos::{LineIndex, Span};

/// One stage-1 finding: a registered code and slug at a span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Registered code, e.g. `R10201`.
    pub code: &'static str,
    /// Registered slug, e.g. `syntax_unexpected`.
    pub slug: &'static str,
    /// Where the finding is; its start is the reported position.
    pub span: Span,
    /// Human text; never matched by tests beyond `message_contains`.
    pub message: String,
}

impl Diagnostic {
    /// `R10101 lexical_invalid` at `span`.
    pub fn lexical_invalid(span: Span, message: impl Into<String>) -> Self {
        Self {
            code: "R10101",
            slug: "lexical_invalid",
            span,
            message: message.into(),
        }
    }

    /// `R10201 syntax_unexpected` at `span`.
    pub fn syntax_unexpected(span: Span, message: impl Into<String>) -> Self {
        Self {
            code: "R10201",
            slug: "syntax_unexpected",
            span,
            message: message.into(),
        }
    }

    /// `<line>:<col>: <code> <slug>: <message>`.
    pub fn render(&self, index: &LineIndex) -> String {
        format!("{}: {self}", index.line_col(self.span.start))
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.code, self.slug, self.message)
    }
}
