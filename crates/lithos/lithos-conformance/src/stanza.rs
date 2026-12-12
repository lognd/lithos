//! `expect.toml` schema 1.

use serde::Deserialize;

/// Case kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Diagnostic case.
    #[default]
    Diagnostic,
    /// Report case.
    Report,
    /// Slice case.
    Slice,
    /// Differential case.
    Differential,
    /// Defect case.
    Defect,
}

/// Case status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Full.
    #[default]
    Full,
    /// Stub.
    Stub,
}

/// A `[[refuse]]` entry.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refuse {
    /// Span start.
    pub at: String,
    /// Substrings.
    pub message_contains: Vec<String>,
    /// Witness.
    pub witness: toml::Table,
    /// Code (entries 2+).
    #[serde(default)]
    pub code: Option<String>,
    /// Slug (entries 2+).
    #[serde(default)]
    pub slug: Option<String>,
}

/// `[accept]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accept {
    /// Tolerated codes.
    pub allow: Vec<String>,
}

/// A stanza.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stanza {
    /// Schema.
    pub schema: i64,
    /// Code.
    pub code: String,
    /// Slug.
    pub slug: String,
    /// Emitter.
    pub emitter: String,
    /// Stage.
    pub stage: i64,
    /// Kind.
    #[serde(default)]
    pub kind: Kind,
    /// Status.
    #[serde(default)]
    pub status: Status,
    /// Also allowed.
    #[serde(default)]
    pub also_allow: Vec<String>,
    /// Refuse entries.
    #[serde(default)]
    pub refuse: Vec<Refuse>,
    /// Accept.
    #[serde(default)]
    pub accept: Option<Accept>,
}

impl Stanza {
    /// Parse.
    ///
    /// # Errors
    /// Not TOML, or a key outside the schema.
    pub fn parse(text: &str) -> Result<Stanza, String> {
        todo!("{text}")
    }

    /// Lint.
    pub fn lint(&self) -> Vec<String> {
        todo!()
    }
}
