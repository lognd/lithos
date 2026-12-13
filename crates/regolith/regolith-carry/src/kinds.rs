//! The kind registry: `data/kinds.toml`, closed per kernel build (lithos 4.8, 2.4.4, CANON K8).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::error::{AcceptError, Refusal};

/// The role a registry row gives its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KindRole {
    /// `value` (v).
    Value,
    /// `intent` (i).
    Intent,
    /// `proof` (p).
    Proof,
    /// Read only by the ledger (`--` in 2.4.4); the header spells it `value`; no `computed_from`.
    Ledger,
    /// `gate` (`Ledger@1` only).
    Gate,
}

/// One registry row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindRow {
    type_name: String,
    version: u32,
    names: Vec<String>,
    role: KindRole,
    owner: String,
    computed_from: bool,
    card: String,
    table: String,
}

impl KindRow {
    /// `Type@n`.
    pub fn schema(&self) -> String {
        format!("{}@{}", self.type_name, self.version)
    }
    /// The type name without the schema version.
    pub fn type_name(&self) -> &str {
        &self.type_name
    }
    /// The schema version.
    pub fn version(&self) -> u32 {
        self.version
    }
    /// The registry row names carrying this type (`t_sample`, `t_dead_ctl`, ..).
    pub fn names(&self) -> &[String] {
        &self.names
    }
    /// The role.
    pub fn role(&self) -> KindRole {
        self.role
    }
    /// Owner and producer, as the registry states them.
    pub fn owner(&self) -> &str {
        &self.owner
    }
    /// Whether the kind carries the `computed_from` envelope field (CANON K36).
    pub fn computed_from_required(&self) -> bool {
        self.computed_from
    }
    /// The owner card.
    pub fn card(&self) -> &str {
        &self.card
    }
    /// The source table (`A`, `B`, `K8`).
    pub fn table(&self) -> &str {
        &self.table
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileRow {
    schema: String,
    names: Vec<String>,
    role: String,
    owner: String,
    computed_from: String,
    card: String,
    table: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    schema: u32,
    kind: Vec<FileRow>,
}

/// The kind registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindRegistry {
    rows: BTreeMap<(String, u32), KindRow>,
}

static BUILTIN: OnceLock<KindRegistry> = OnceLock::new();

/// Split `Type@n`.
pub(crate) fn split_schema(s: &str) -> Option<(&str, u32)> {
    let (t, n) = s.split_once('@')?;
    let ok_t = t.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    let ok_n = !n.is_empty() && !n.starts_with('0') && n.bytes().all(|c| c.is_ascii_digit());
    if ok_t && ok_n {
        Some((t, n.parse().ok()?))
    } else {
        None
    }
}

impl KindRegistry {
    /// The registry of this kernel build, from `data/kinds.toml`.
    ///
    /// # Panics
    /// When the shipped file fails the registry build; the crate's tests load it.
    pub fn builtin() -> &'static KindRegistry {
        BUILTIN.get_or_init(|| {
            KindRegistry::from_toml(include_str!("../data/kinds.toml"))
                .unwrap_or_else(|e| panic!("data/kinds.toml fails the registry build: {e}"))
        })
    }

    /// Build a registry from the text of a `kinds.toml`.
    ///
    /// # Errors
    /// A TOML or schema error, an unknown role or rule, a malformed `Type@n`, or a repeated row.
    pub fn from_toml(text: &str) -> Result<KindRegistry, String> {
        let f: File = toml::from_str(text).map_err(|e| e.to_string())?;
        if f.schema != 1 {
            return Err(format!("kinds.toml schema {} unsupported", f.schema));
        }
        let mut rows = BTreeMap::new();
        for r in f.kind {
            let (t, n) =
                split_schema(&r.schema).ok_or_else(|| format!("bad schema {:?}", r.schema))?;
            let role = match r.role.as_str() {
                "value" => KindRole::Value,
                "intent" => KindRole::Intent,
                "proof" => KindRole::Proof,
                "ledger" => KindRole::Ledger,
                "gate" => KindRole::Gate,
                o => return Err(format!("{}: unknown role {o:?}", r.schema)),
            };
            let computed_from = match r.computed_from.as_str() {
                "required" => true,
                "none" => false,
                o => return Err(format!("{}: unknown computed_from rule {o:?}", r.schema)),
            };
            if computed_from != (role == KindRole::Value) {
                return Err(format!(
                    "{}: computed_from rule disagrees with role",
                    r.schema
                ));
            }
            let row = KindRow {
                type_name: t.to_owned(),
                version: n,
                names: r.names,
                role,
                owner: r.owner,
                computed_from,
                card: r.card,
                table: r.table,
            };
            if rows.insert((t.to_owned(), n), row).is_some() {
                return Err(format!("{} registered twice", r.schema));
            }
        }
        Ok(KindRegistry { rows })
    }

    /// The row of a header `kind` (`Type@n`).
    ///
    /// # Errors
    /// `R00803 kind_unregistered` for a malformed or unknown type; `R26002 registry_mismatch`
    /// for a registered type at a schema version this registry does not hold.
    pub fn lookup(&self, kind: &str) -> Result<&KindRow, AcceptError> {
        let Some((t, n)) = split_schema(kind) else {
            return Err(AcceptError::new(
                Refusal::KindUnregistered,
                0,
                format!("kind {kind:?} is not Type@n"),
            ));
        };
        if let Some(r) = self.rows.get(&(t.to_owned(), n)) {
            return Ok(r);
        }
        if self.rows.keys().any(|(k, _)| k == t) {
            return Err(AcceptError::new(
                Refusal::RegistryMismatch,
                0,
                format!("{t} is registered, but not at schema version {n}"),
            ));
        }
        Err(AcceptError::new(
            Refusal::KindUnregistered,
            0,
            format!("kind {kind:?} is not in the registry"),
        ))
    }

    /// Every row, in `(type, version)` order.
    pub fn rows(&self) -> impl Iterator<Item = &KindRow> {
        self.rows.values()
    }
}
