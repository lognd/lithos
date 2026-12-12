//! `expect.toml` schema 1 (lithos 11.11, `expect.toml`, schema 1): the case stanza and its lint.
//!
//! Parsing refuses any key that is not a row of the schema table (serde `deny_unknown_fields`);
//! [`Stanza::lint`] checks the rules a well-typed stanza can still break.

use std::collections::BTreeMap;

use regolith_diag::Code;
use serde::Deserialize;

/// The case kind (decision N14-L33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// One registered code: refusal, span, message, witness, and the accepted fix.
    #[default]
    Diagnostic,
    /// The exact rows a verb prints.
    Report,
    /// The ledger rows and diagnostics of one vertical-slice output.
    Slice,
    /// Two workspaces whose builds must not differ (CANON K80).
    Differential,
    /// A fault injected into a test build of the tool.
    Defect,
}

impl Kind {
    /// The spelling in `expect.toml`.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Diagnostic => "diagnostic",
            Kind::Report => "report",
            Kind::Slice => "slice",
            Kind::Differential => "differential",
            Kind::Defect => "defect",
        }
    }
}

/// Whether the case is written (`full`) or generated and not yet runnable (`stub`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Runnable.
    #[default]
    Full,
    /// Reported as `uncased`, never run (decision N14-L14).
    Stub,
}

/// One `[[refuse]]` entry: a diagnostic the refuse run must emit exactly once.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refuse {
    /// `<path>:<line>:<col>` of the primary span start, 1-based, relative to `refuse/`.
    pub at: String,
    /// Substrings of the rendered message (template plus fix-it).
    pub message_contains: Vec<String>,
    /// Witness fields as the printer renders them; empty when the case checks none.
    pub witness: toml::Table,
    /// The code of entry 2 and later; entry 1 takes the top-level code.
    #[serde(default)]
    pub code: Option<String>,
    /// The slug of entry 2 and later.
    #[serde(default)]
    pub slug: Option<String>,
}

/// `[accept]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accept {
    /// Codes tolerated in the accept run.
    pub allow: Vec<String>,
}

/// `[run]`: the verb and arguments of a slice or differential case.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// The verb.
    pub verb: String,
    /// Further arguments.
    #[serde(default)]
    pub args: Vec<String>,
}

/// The `build` key: one command line, or in a differential case one per member.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Build {
    /// A command line, split on spaces, run with no shell.
    Line(String),
    /// Member -> command line (differential cases).
    PerMember(BTreeMap<String, String>),
}

/// One `expect.toml`, schema 1. Field names are the keys of the lithos 11.11 schema table.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stanza {
    /// Always 1.
    pub schema: i64,
    /// The primary code (absent in slice and report cases, which have none).
    #[serde(default)]
    pub code: Option<String>,
    /// The code's registered slug.
    #[serde(default)]
    pub slug: Option<String>,
    /// Who emits the code.
    #[serde(default)]
    pub emitter: Option<String>,
    /// The code's stage digit.
    #[serde(default)]
    pub stage: Option<i64>,
    /// The emitting product's own pipeline stage, when it emits outside the code's stage.
    #[serde(default)]
    pub emitter_stage: Option<i64>,
    /// The verb (default `check`).
    #[serde(default)]
    pub verb: Option<String>,
    /// Further arguments.
    #[serde(default)]
    pub args: Vec<String>,
    /// Codes the refuse run may also print.
    #[serde(default)]
    pub also_allow: Vec<String>,
    /// The case kind.
    #[serde(default)]
    pub kind: Kind,
    /// The fault name of a defect case.
    #[serde(default)]
    pub inject: Option<String>,
    /// The fixture-building command line.
    #[serde(default)]
    pub build: Option<Build>,
    /// `[run]` of slice and differential cases.
    #[serde(default)]
    pub run: Option<Run>,
    /// The expected diagnostics of the refuse run.
    #[serde(default)]
    pub refuse: Vec<Refuse>,
    /// `[accept]`.
    #[serde(default)]
    pub accept: Option<Accept>,
    /// `full` or `stub`.
    #[serde(default)]
    pub status: Status,
    /// The CANON K80 edit of a differential case.
    #[serde(default)]
    pub edit: Option<String>,
    /// The argument sets of edit `e`.
    #[serde(default)]
    pub flags: Option<Vec<Vec<String>>>,
    /// Stub only: the registry row's tier.
    #[serde(default)]
    pub tier: Option<String>,
    /// Stub only: the defining section.
    #[serde(default)]
    pub section: Option<String>,
    /// Stub only: always `[]`.
    #[serde(default)]
    pub message_contains: Option<Vec<String>>,
    /// Slice: the expected exit.
    #[serde(default)]
    pub exit: Option<i64>,
    /// Slice: the expected ledger rows.
    #[serde(default)]
    pub ledger: Option<Vec<toml::Table>>,
    /// Slice: the expected diagnostics.
    #[serde(default)]
    pub diagnostic: Option<Vec<toml::Table>>,
}

/// The `<step>` values of `kernel(<step>)`.
const KERNEL_STEPS: [&str; 8] = [
    "syntax",
    "names",
    "carry_io",
    "type_spine",
    "relation_check",
    "ledger_join",
    "registry",
    "conformance",
];

/// The other emitter spellings.
const EMITTERS: [&str; 8] = [
    "quartzite",
    "galena",
    "cuprite",
    "hematite",
    "fluorite",
    "producer",
    "runner",
    "cli",
];

/// The top-level `verb` values (`build <variant>` is written in `[run]` only).
const VERBS: [&str; 8] = [
    "check",
    "check --release",
    "check --ladder",
    "test",
    "bench import",
    "bench plan",
    "derive",
    "lock",
];

/// The `edit` values (`d` is v1).
const EDITS: [&str; 5] = ["a", "a_aliases", "b", "c", "e"];

/// True when `emitter` is one of the spellings of the schema table.
pub fn emitter_is_valid(emitter: &str) -> bool {
    if EMITTERS.contains(&emitter) {
        return true;
    }
    emitter
        .strip_prefix("kernel(")
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|step| KERNEL_STEPS.contains(&step))
}

/// A parsed `at`: path, line and column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct At {
    /// Path relative to the case workspace.
    pub path: String,
    /// 1-based line.
    pub line: u32,
    /// 1-based column.
    pub col: u32,
}

/// Parse `<path>:<line>:<col>` (1-based); the path may itself hold no other `:`-number suffix.
pub fn parse_at(at: &str) -> Option<At> {
    let mut parts = at.rsplitn(3, ':');
    let col: u32 = parts.next()?.parse().ok()?;
    let line: u32 = parts.next()?.parse().ok()?;
    let path = parts.next()?;
    (line >= 1 && col >= 1 && !path.is_empty()).then(|| At {
        path: path.to_owned(),
        line,
        col,
    })
}

impl Stanza {
    /// Parse one `expect.toml`.
    ///
    /// # Errors
    /// The text is not TOML, a required key is missing, a value has the wrong type, or a key is
    /// not a row of the schema table.
    pub fn parse(text: &str) -> Result<Stanza, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// The stanza lint (`tools/conformance_lint.py` and the runner share these rules): every
    /// broken rule as one message; empty when the stanza is well-formed.
    pub fn lint(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.schema != 1 {
            out.push(format!(
                "schema = {}: a runner refuses any schema but 1",
                self.schema
            ));
        }
        self.lint_identity(&mut out);
        if let Some(verb) = &self.verb
            && !VERBS.contains(&verb.as_str())
        {
            out.push(format!(
                "verb `{verb}` is not a top-level verb of the schema"
            ));
        }
        for (key, set) in [
            ("tier", self.tier.is_some()),
            ("section", self.section.is_some()),
            ("message_contains", self.message_contains.is_some()),
        ] {
            if set && self.status != Status::Stub {
                out.push(format!("`{key}` is a stub-only key"));
            }
        }
        if self.build.is_some() && self.status == Status::Stub {
            out.push("a case with `build` is never a stub".to_owned());
        }
        self.lint_kind(&mut out);
        self.lint_refuse(&mut out);
        out
    }

    /// `code`, `slug`, `emitter` and `stage`: required except in slice and report cases (lithos
    /// 14.5.6 lists the slice keys and 11.11 the report keys; neither names a primary code), and
    /// checked whenever present.
    fn lint_identity(&self, out: &mut Vec<String>) {
        if !matches!(self.kind, Kind::Slice | Kind::Report) {
            for (key, set) in [
                ("code", self.code.is_some()),
                ("slug", self.slug.is_some()),
                ("emitter", self.emitter.is_some()),
                ("stage", self.stage.is_some()),
            ] {
                if !set {
                    out.push(format!("a {} case needs `{key}`", self.kind.as_str()));
                }
            }
        }
        if let Some(code) = &self.code {
            match (code.parse::<Code>(), self.stage) {
                (Ok(c), Some(stage)) if i64::from(c.stage()) != stage => out.push(format!(
                    "stage = {stage} is not the first digit of code {code}"
                )),
                (Ok(_), _) => {}
                (Err(e), _) => out.push(format!("code: {e}")),
            }
        }
        if let Some(emitter) = &self.emitter
            && !emitter_is_valid(emitter)
        {
            out.push(format!("emitter `{emitter}` is not in the schema's list"));
        }
    }

    /// The keys a kind requires.
    fn lint_kind(&self, out: &mut Vec<String>) {
        let full = self.status == Status::Full;
        match self.kind {
            Kind::Diagnostic if full => {
                if self.refuse.is_empty() {
                    out.push("a full diagnostic case needs [[refuse]]".to_owned());
                }
                if self.accept.is_none() {
                    out.push("a full diagnostic case needs [accept]".to_owned());
                }
            }
            Kind::Defect if full && self.inject.is_none() => {
                out.push("a full defect case needs `inject`".to_owned());
            }
            Kind::Slice | Kind::Differential if full && self.run.is_none() => {
                out.push(format!("a {} case needs [run]", self.kind.as_str()));
            }
            _ => {}
        }
        if self.kind == Kind::Differential {
            match self.edit.as_deref() {
                None => out.push("a differential case needs `edit`".to_owned()),
                Some(e) if !EDITS.contains(&e) => out.push(format!("edit `{e}` is not a K80 edit")),
                Some("e") if full && self.flags.is_none() => {
                    out.push("edit `e` needs `flags`".to_owned());
                }
                Some(_) => {}
            }
        }
    }

    /// Entry 1 takes code and slug from the top level; later entries name theirs.
    fn lint_refuse(&self, out: &mut Vec<String>) {
        for (i, r) in self.refuse.iter().enumerate() {
            let n = i + 1;
            if parse_at(&r.at).is_none() {
                out.push(format!(
                    "[[refuse]] entry {n}: at `{}` is not <path>:<line>:<col>, 1-based",
                    r.at
                ));
            }
            let named = r.code.is_some() || r.slug.is_some();
            if n == 1 && named {
                out.push("[[refuse]] entry 1 takes code and slug from the top level".to_owned());
            }
            if n > 1 && (r.code.is_none() || r.slug.is_none()) {
                out.push(format!("[[refuse]] entry {n} needs its own code and slug"));
            }
            if let Some(code) = &r.code
                && let Err(e) = code.parse::<Code>()
            {
                out.push(format!("[[refuse]] entry {n}: code: {e}"));
            }
        }
    }

    /// The code and slug of `[[refuse]]` entry `i` (0-based); empty strings where the stanza
    /// names none (a stanza that passed [`Stanza::lint`] always names them).
    pub fn refuse_code(&self, i: usize) -> (&str, &str) {
        let r = &self.refuse[i];
        match (i, &r.code, &r.slug) {
            (0, _, _) | (_, None, _) | (_, _, None) => (
                self.code.as_deref().unwrap_or_default(),
                self.slug.as_deref().unwrap_or_default(),
            ),
            (_, Some(c), Some(s)) => (c.as_str(), s.as_str()),
        }
    }
}
