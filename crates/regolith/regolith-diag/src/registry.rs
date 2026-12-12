//! IC-DIAG `Row` and `Registry`, generated from `docs/spec/CODES.md` (lithos 4.11).
//!
//! The 4.11 registry is one TOML file per code letter; none exists yet, so the registry is
//! parsed from the code index. A duplicate code, a duplicate slug within one letter (RENUMBER
//! R23-5), a malformed code, slug or tier, or a code filed under another letter's section fails
//! the parse, which is the registry build.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use crate::level::{Emitter, Product, Severity, Tier};
use crate::{Code, Letter};

/// One registered code (IC-DIAG `Row`). Fields that `CODES.md` does not carry (`card`, `since`,
/// `renumbered_from`) are left out until the per-letter registry TOML exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    code: Code,
    slug: String,
    template: String,
    fixit: Option<String>,
    waivable: bool,
    emitter: Emitter,
    owner: Product,
    tier: Tier,
    section: String,
    cases: Vec<String>,
}

impl Row {
    /// The code.
    pub fn code(&self) -> Code {
        self.code
    }

    /// The `snake_case` slug, the waiver name.
    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// The message template (`<name>` placeholders).
    pub fn template(&self) -> &str {
        &self.template
    }

    /// The fix-it template, when the row states one.
    pub fn fixit(&self) -> Option<&str> {
        self.fixit.as_deref()
    }

    /// Whether a counted waiver may lower the level. `CODES.md` carries no flag, so every row is
    /// not waivable (always `error`) until the registry TOML says otherwise.
    pub fn waivable(&self) -> bool {
        self.waivable
    }

    /// The emitter the row states, or the family default of lithos 11.11.
    pub fn emitter(&self) -> &Emitter {
        &self.emitter
    }

    /// The owner of the code letter.
    pub fn owner(&self) -> Product {
        self.owner
    }

    /// The tier that implements the check.
    pub fn tier(&self) -> Tier {
        self.tier
    }

    /// The defining section, relative to `docs/spec/`.
    pub fn section(&self) -> &str {
        &self.section
    }

    /// The conformance case directories, one per emitter for a role code.
    pub fn cases(&self) -> &[String] {
        &self.cases
    }
}

/// Why the registry build failed: one row, one reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryError {
    line: usize,
    reason: String,
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CODES.md line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for RegistryError {}

/// The merged registry (IC-DIAG `Registry`).
#[derive(Debug, Clone, Default)]
pub struct Registry {
    rows: Vec<Row>,
    by_code: BTreeMap<Code, usize>,
    by_slug: BTreeMap<String, Vec<usize>>,
}

static BUILTIN: OnceLock<Registry> = OnceLock::new();

impl Registry {
    /// The registry of this toolchain, generated from the `CODES.md` it was built with.
    ///
    /// # Panics
    ///
    /// When that `CODES.md` fails the registry build; the crate's tests load it, so a
    /// failing index never ships.
    pub fn builtin() -> &'static Registry {
        BUILTIN.get_or_init(|| {
            let text = include_str!("../../../../docs/spec/CODES.md");
            match Registry::from_codes_md(text) {
                Ok(r) => r,
                Err(errs) => panic!("CODES.md fails the registry build: {errs:?}"),
            }
        })
    }

    /// Build a registry from the text of `CODES.md`: every table row under a product section
    /// heading; the retired table is not registered.
    ///
    /// # Errors
    ///
    /// Every row that fails the registry build, with its line and reason.
    pub fn from_codes_md(text: &str) -> Result<Registry, Vec<RegistryError>> {
        let mut reg = Registry::default();
        let mut errs = Vec::new();
        let mut section: Option<Product> = None;
        for (i, line) in text.lines().enumerate() {
            let n = i + 1;
            if let Some(h) = line.strip_prefix("## ") {
                section = h.trim().parse::<Product>().ok();
                continue;
            }
            let Some(owner) = section else { continue };
            if !line.starts_with("| `") {
                continue;
            }
            match parse_row(line, owner) {
                Ok(row) => {
                    if let Err(reason) = reg.insert(row) {
                        errs.push(RegistryError { line: n, reason });
                    }
                }
                Err(reason) => errs.push(RegistryError { line: n, reason }),
            }
        }
        if errs.is_empty() { Ok(reg) } else { Err(errs) }
    }

    fn insert(&mut self, row: Row) -> Result<(), String> {
        if self.by_code.contains_key(&row.code) {
            return Err(format!("duplicate code {} {}", row.code, row.slug));
        }
        let letter = row.code.letter();
        let same = self.by_slug.get(&row.slug).into_iter().flatten();
        if let Some(&j) = same
            .copied()
            .find(|&j| self.rows[j].code.letter() == letter)
            .as_ref()
        {
            return Err(format!(
                "duplicate slug {} in letter {} ({} {} and {} {})",
                row.slug,
                letter.as_char(),
                self.rows[j].code,
                row.slug,
                row.code,
                row.slug
            ));
        }
        let idx = self.rows.len();
        self.by_code.insert(row.code, idx);
        self.by_slug.entry(row.slug.clone()).or_default().push(idx);
        self.rows.push(row);
        Ok(())
    }

    /// Every row, in `CODES.md` order.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The row of `code`.
    pub fn get(&self, code: Code) -> Option<&Row> {
        self.by_code.get(&code).map(|&i| &self.rows[i])
    }

    /// The row named by `key`, a code or a slug (`lithos explain <code | slug>`). A slug shared
    /// by two letters names no one row and gives `None`; ask by code.
    pub fn explain(&self, key: &str) -> Option<&Row> {
        if let Ok(code) = key.parse::<Code>() {
            return self.get(code);
        }
        match self.by_slug.get(key).map(Vec::as_slice) {
            Some([i]) => Some(&self.rows[*i]),
            _ => None,
        }
    }

    /// The level `code` is printed at when policy asks for `requested`: a code that is not
    /// waivable (or not registered) is always `error`.
    pub fn level(&self, code: Code, requested: Severity) -> Severity {
        match self.get(code) {
            Some(row) if row.waivable => requested,
            _ => Severity::Error,
        }
    }
}

/// Parse one table row: `| `CODE slug` | meaning | tier | [sec](path) | `case`;`case` |`.
fn parse_row(line: &str, owner: Product) -> Result<Row, String> {
    let inner = line
        .strip_prefix("| ")
        .and_then(|s| s.strip_suffix(" |"))
        .ok_or("row is not `| .. |`")?;
    let mut right = inner.rsplitn(4, " | ");
    let (Some(cases), Some(section), Some(tier), Some(rest)) =
        (right.next(), right.next(), right.next(), right.next())
    else {
        return Err("row has fewer than five cells".into());
    };
    let (head, meaning) = rest.split_once(" | ").ok_or("row has no meaning cell")?;
    let head = head
        .strip_prefix('`')
        .and_then(|s| s.strip_suffix('`'))
        .ok_or("code cell is not quoted")?;
    let (code, slug) = head.split_once(' ').ok_or("code cell has no slug")?;
    let code: Code = code.parse().map_err(|e| format!("{e}"))?;
    if !is_slug(slug) {
        return Err(format!("{code} `{slug}`: slug is not snake_case"));
    }
    if Product::of_letter(code.letter()) != owner {
        return Err(format!(
            "{code} {slug}: letter {} filed under section {owner}",
            code.letter().as_char()
        ));
    }
    let tier: Tier = tier
        .trim()
        .parse()
        .map_err(|e| format!("{code} {slug}: {e}"))?;
    let section = section
        .rsplit_once("](")
        .and_then(|(_, p)| p.strip_suffix(')'))
        .unwrap_or(section)
        .to_owned();
    let cases = cases
        .trim_matches('`')
        .split(';')
        .map(|c| c.trim().trim_matches('`').to_owned())
        .filter(|c| !c.is_empty())
        .collect();
    let emitter = stated_emitter(meaning).unwrap_or_else(|| Emitter::default_for(code));
    let (template, fixit) = split_meaning(meaning);
    Ok(Row {
        code,
        slug: slug.to_owned(),
        template,
        fixit,
        waivable: false,
        emitter,
        owner,
        tier,
        section,
        cases,
    })
}

fn is_slug(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// An emitter the meaning cell states, as in ``emitter `cli` ``.
fn stated_emitter(meaning: &str) -> Option<Emitter> {
    let (_, after) = meaning.split_once("emitter `")?;
    let (e, _) = after.split_once('`')?;
    e.parse().ok()
}

/// Split a meaning cell into the message template and the fix-it. A quoted `template: ".."`
/// is the template; otherwise the text before `fix-it:`. A quoted fix-it ends at its closing
/// quote; an unquoted one at `; ` or at the parenthesis that encloses it.
fn split_meaning(meaning: &str) -> (String, Option<String>) {
    let fix_at = meaning.find("fix-it: ");
    let fixit = fix_at.map(|i| take_clause(&meaning[i + "fix-it: ".len()..]));
    let template = if let Some(i) = meaning.find("template: \"") {
        quoted(&meaning[i + "template: ".len()..])
    } else {
        let end = fix_at.unwrap_or(meaning.len());
        meaning[..end]
            .trim_end_matches([' ', ';', ',', '('])
            .to_owned()
    };
    (template, fixit.filter(|f| !f.is_empty()))
}

/// The text of a leading quoted string, or the clause up to `; ` or an unbalanced `)`.
fn take_clause(s: &str) -> String {
    if s.starts_with('"') {
        return quoted(s);
    }
    let mut depth = 0i32;
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' if depth == 0 => return s[..i].trim().to_owned(),
            b')' => depth -= 1,
            b';' if depth == 0 && bytes.get(i + 1) == Some(&b' ') => {
                return s[..i].trim().to_owned();
            }
            _ => {}
        }
    }
    s.trim().to_owned()
}

/// The content of the quoted string `s` starts with.
fn quoted(s: &str) -> String {
    let body = &s[1..];
    body.find('"').map_or(body, |j| &body[..j]).to_owned()
}

impl Letter {
    /// The owner of this letter's code block.
    pub fn owner(self) -> Product {
        Product::of_letter(self)
    }
}
