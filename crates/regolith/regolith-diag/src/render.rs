//! IC-DIAG `Diagnostic` and the one printer: text and JSON (lithos 10.1, 13.11; U-D14).

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;

use crate::Code;
use crate::level::{Emitter, Severity};
use crate::registry::{Registry, Row};

/// A source span, 1-based.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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

/// The machine-applicable part of a fix-it. lithos 10.1 prints `with` and no `end_line`; 13.11
/// prints `end_line` and no `with`. Both are needed to apply an edit, so the printer writes all
/// five (reported for the spec editor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Replace {
    /// Start line.
    pub line: u32,
    /// Start column.
    pub col: u32,
    /// End line.
    pub end_line: u32,
    /// End column.
    pub end_col: u32,
    /// The replacement text.
    pub with: String,
}

/// A fix-it: its text and, when machine-applicable, the replacement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FixIt {
    /// The fix-it as printed.
    pub text: String,
    /// Present when the fix is machine-applicable.
    pub replace: Option<Replace>,
}

/// One diagnostic (IC-DIAG `Diagnostic`), plus the `emitter` and `witness` that lithos 11.11
/// compares and the `reason` of decision Q127.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    code: Code,
    args: Vec<(String, String)>,
    span: Option<Span>,
    severity: Severity,
    notes: Vec<String>,
    fixit: Option<FixIt>,
    emitter: Option<Emitter>,
    witness: BTreeMap<String, String>,
    reason: Option<String>,
}

impl Diagnostic {
    /// A diagnostic of `code` at level `error`, with nothing else filled.
    pub fn new(code: Code) -> Diagnostic {
        Diagnostic {
            code,
            args: Vec::new(),
            span: None,
            severity: Severity::Error,
            notes: Vec::new(),
            fixit: None,
            emitter: None,
            witness: BTreeMap::new(),
            reason: None,
        }
    }

    /// Fill the template placeholder `<name>` with `value`.
    #[must_use]
    pub fn arg(mut self, name: impl Into<String>, value: impl Into<String>) -> Diagnostic {
        self.args.push((name.into(), value.into()));
        self
    }

    /// Set the primary span.
    #[must_use]
    pub fn span(mut self, span: Span) -> Diagnostic {
        self.span = Some(span);
        self
    }

    /// Set the level policy asks for; the printer raises a non-waivable code to `error`.
    #[must_use]
    pub fn severity(mut self, severity: Severity) -> Diagnostic {
        self.severity = severity;
        self
    }

    /// Add a note line.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Diagnostic {
        self.notes.push(note.into());
        self
    }

    /// Set the fix-it; without one, the row's fix-it template is printed with no `replace`.
    #[must_use]
    pub fn fixit(mut self, fixit: FixIt) -> Diagnostic {
        self.fixit = Some(fixit);
        self
    }

    /// Set the emitter; without one, the row's emitter is printed.
    #[must_use]
    pub fn emitter(mut self, emitter: Emitter) -> Diagnostic {
        self.emitter = Some(emitter);
        self
    }

    /// Add a structured witness field, its value as the printer renders it.
    #[must_use]
    pub fn witness(mut self, name: impl Into<String>, value: impl Into<String>) -> Diagnostic {
        self.witness.insert(name.into(), value.into());
        self
    }

    /// Set the `reason` field (`R26341 ledger_not_released`, decision Q127).
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Diagnostic {
        self.reason = Some(reason.into());
        self
    }

    /// The code.
    pub fn code(&self) -> Code {
        self.code
    }

    /// The primary span, when one is set.
    pub fn at(&self) -> Option<&Span> {
        self.span.as_ref()
    }

    /// The diagnostic with its span moved by `span` (which sees the span as it is, and may keep
    /// it) and every argument, witness value and note passed through `text`.
    #[must_use]
    pub fn remapped(
        mut self,
        span: impl FnOnce(&Span) -> Option<Span>,
        text: impl Fn(&str) -> String,
    ) -> Diagnostic {
        self.span = self.span.take().map(|s| span(&s).unwrap_or(s));
        self.args.iter_mut().for_each(|(_, v)| *v = text(v));
        self.witness.values_mut().for_each(|v| *v = text(v));
        self.notes.iter_mut().for_each(|n| *n = text(n));
        self
    }
}

/// The code is not in the registry, so the printer cannot print it with its slug (CANON K13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unregistered(pub Code);

impl fmt::Display for Unregistered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "code {} is not registered; a code never prints without its slug",
            self.0
        )
    }
}

impl std::error::Error for Unregistered {}

/// The JSON object, fields in the order of lithos 10.1, then `reason`, `emitter`, `witness`.
#[derive(Serialize)]
struct JsonDiagnostic<'a> {
    v: u32,
    code: String,
    slug: &'a str,
    severity: &'static str,
    span: Option<&'a Span>,
    message: String,
    fixit: Option<FixIt>,
    notes: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'a str>,
    emitter: String,
    witness: &'a BTreeMap<String, String>,
}

fn fill(template: &str, args: &[(String, String)]) -> String {
    args.iter().fold(template.to_owned(), |s, (k, v)| {
        s.replace(&format!("<{k}>"), v)
    })
}

/// Sentence case with a closing period (decision Q506).
fn sentence(mut s: String) -> String {
    if let Some(first) = s.get(..1)
        && first.bytes().all(|b| b.is_ascii_lowercase())
    {
        let up = first.to_ascii_uppercase();
        s.replace_range(..1, &up);
    }
    if !s.ends_with('.') {
        s.push('.');
    }
    s
}

struct Resolved<'a> {
    row: &'a Row,
    severity: Severity,
    message: String,
    fixit: Option<FixIt>,
}

fn resolve<'a>(d: &Diagnostic, r: &'a Registry) -> Result<Resolved<'a>, Unregistered> {
    let row = r.get(d.code).ok_or(Unregistered(d.code))?;
    let fixit = d.fixit.clone().or_else(|| {
        row.fixit().map(|t| FixIt {
            text: fill(t, &d.args),
            replace: None,
        })
    });
    Ok(Resolved {
        row,
        severity: r.level(d.code, d.severity),
        message: sentence(fill(row.template(), &d.args)),
        fixit,
    })
}

/// The text form: `<code> <slug>: <message>`, `  --> <file>:<line>:<col>`, `  = fix: ..`,
/// `  = note: ..`, each line ending in LF.
///
/// # Errors
///
/// [`Unregistered`] when the code has no row.
pub fn render_text(d: &Diagnostic, r: &Registry) -> Result<String, Unregistered> {
    let x = resolve(d, r)?;
    let head = format!("{} {}: {}", d.code, x.row.slug(), x.message);
    let span = d
        .span
        .iter()
        .map(|s| format!("  --> {}:{}:{}", s.file, s.line, s.col));
    let fix = x.fixit.iter().map(|f| format!("  = fix: {}", f.text));
    let notes = d.notes.iter().map(|n| format!("  = note: {n}"));
    Ok(std::iter::once(head)
        .chain(span)
        .chain(fix)
        .chain(notes)
        .map(|l| l + "\n")
        .collect())
}

fn json_object<'a>(d: &'a Diagnostic, x: &Resolved<'a>) -> JsonDiagnostic<'a> {
    JsonDiagnostic {
        v: 1,
        code: d.code.to_string(),
        slug: x.row.slug(),
        severity: x.severity.as_str(),
        span: d.span.as_ref(),
        message: x.message.clone(),
        fixit: x.fixit.clone(),
        notes: &d.notes,
        reason: d.reason.as_deref(),
        emitter: d.emitter.unwrap_or(*x.row.emitter()).to_string(),
        witness: &d.witness,
    }
}

/// The JSON object of `--format json` as a value.
///
/// # Errors
///
/// [`Unregistered`] when the code has no row.
///
/// # Panics
///
/// Never: the object holds only strings, integers, arrays and maps.
pub fn render_json(d: &Diagnostic, r: &Registry) -> Result<serde_json::Value, Unregistered> {
    let x = resolve(d, r)?;
    Ok(serde_json::to_value(json_object(d, &x)).expect("a diagnostic always serializes"))
}

/// The JSON object as one stream line (no trailing LF), fields in the order of lithos 10.1.
///
/// # Errors
///
/// [`Unregistered`] when the code has no row.
///
/// # Panics
///
/// Never: the object holds only strings, integers, arrays and maps.
pub fn render_json_line(d: &Diagnostic, r: &Registry) -> Result<String, Unregistered> {
    let x = resolve(d, r)?;
    Ok(serde_json::to_string(&json_object(d, &x)).expect("a diagnostic always serializes"))
}
