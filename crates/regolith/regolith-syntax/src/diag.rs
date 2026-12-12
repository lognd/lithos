//! Stage-1 diagnostics of the syntax pass, printed `<code> <slug>` (CANON K30).
//!
//! A local value type: the parser runs before a file path is known; [`Diagnostic::to_diag`]
//! converts it to the `regolith-diag` object (IC-DIAG).

use std::fmt;

use crate::pos::{LineIndex, Span};

/// The stage-1 codes this crate emits, with their registered slugs (CODES.md).
pub const SYNTAX_CODES: &[(&str, &str)] = &[
    ("R10101", "lexical_invalid"),
    ("R10102", "reserved_word_as_name"),
    ("R10103", "unit_bare_si_prefix"),
    ("R10104", "unit_compound_suffix"),
    ("R10105", "literal_prefix_case_confusable"),
    ("R10106", "name_case_invalid"),
    ("R10107", "line_end_or_tab_noncanonical"),
    ("R10201", "syntax_unexpected"),
    ("R10202", "directive_unknown"),
    ("R10203", "directive_target_invalid"),
    ("R10204", "keyword_foreign"),
    ("R10205", "precedence_undefined_between_groups"),
    ("R10206", "comparison_chained"),
    ("R10207", "operator_whitespace_asymmetric"),
    ("R10208", "unit_type_parens"),
    ("R10209", "elab_list_empty"),
    ("R10210", "argument_positional_after_named"),
    ("R10211", "terminator_mismatch"),
    ("R10212", "keyword_near_miss"),
];

/// The level a finding is raised at (lithos 4.11): an error refuses the file, a report does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Level {
    /// Not waivable; the file does not compile.
    Error,
    /// Level `report`: printed, the file still compiles.
    Report,
}

/// The stage-1 codes raised at level `report` (4.11).
const REPORT_CODES: &[&str] = &["R10107"];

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
    /// A finding of `code` (its slug looked up in [`SYNTAX_CODES`]) at `span`.
    ///
    /// # Panics
    ///
    /// Panics when `code` is not a stage-1 syntax code of this crate.
    pub fn new(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        let slug = SYNTAX_CODES
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, s)| *s)
            .expect("a syntax code");
        Self {
            code,
            slug,
            span,
            message: message.into(),
        }
    }

    /// The `regolith-diag` object of this finding in file `file` (a workspace-relative path).
    ///
    /// # Panics
    ///
    /// Panics when the code does not parse, which [`SYNTAX_CODES`] rules out.
    pub fn to_diag(&self, file: &str, index: &LineIndex) -> regolith_diag::Diagnostic {
        let a = index.line_col(self.span.start);
        let b = index.line_col(self.span.end);
        let code = self.code.parse().expect("a registered code");
        regolith_diag::Diagnostic::new(code)
            .span(regolith_diag::Span {
                file: file.to_owned(),
                line: a.line,
                col: a.col,
                end_line: b.line,
                end_col: b.col,
            })
            .note(self.message.clone())
    }

    /// The level of this finding's code.
    pub fn level(&self) -> Level {
        if REPORT_CODES.contains(&self.code) {
            Level::Report
        } else {
            Level::Error
        }
    }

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
