//! IC-DIAG `Row` and `Registry`, generated from `docs/spec/CODES.md` (lithos 4.11).
//!
//! The 4.11 registry is one TOML file per code letter; none exists yet, so the registry is
//! parsed from the code index. A duplicate code, a duplicate slug within one letter (RENUMBER
//! R23-5), a malformed code, slug or tier, or a code filed under another letter's section fails
//! the parse, which is the registry build.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use crate::Code;
use crate::level::{Emitter, Product, Severity, Tier};

/// One registered code (IC-DIAG `Row`). Fields that `CODES.md` does not carry (`card`, `since`,
/// `renumbered_from`) are left out until the per-letter registry TOML exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    code: Code,
    slug: String,
    template: String,
    fixit: Option<String>,
    waivable: bool,
    /// The meaning cell says the row is a fixed `report` where it does not refuse (N14-L359).
    fixed_report: bool,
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
            Some(row) if row.waivable || row.fixed_report => requested,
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
    let template = strip_notes(&template);
    let fixit = fixit.map(|f| strip_notes(&f));
    Ok(Row {
        code,
        slug: slug.to_owned(),
        template,
        fixit,
        waivable: false,
        fixed_report: meaning.contains("fixed `report`"),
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
        let mut t = meaning[..end]
            .trim_end_matches([' ', ';', ',', '('])
            .to_owned();
        // A `fix-it:` written inside a parenthesis leaves it open here.
        let open = t.matches('(').count();
        for _ in t.matches(')').count()..open {
            t.push(')');
        }
        t
    };
    (template, fixit.filter(|f| !f.is_empty()))
}

/// Drop the notes `CODES.md` keeps for spec editors (decision and task ids, split history) from a
/// message. A parenthesis (closed or cut off) loses its `; ` and `, ` separated parts that are
/// such notes, and goes when none is left; outside one, a `; ` clause naming a decision goes.
fn strip_notes(s: &str) -> String {
    let out = strip_nested(s, 0);
    let clauses: Vec<&str> = out
        .split("; ")
        .filter(|c| !c.split_whitespace().any(is_task_id_word))
        .collect();
    clauses.join("; ").trim().to_owned()
}

/// How many parentheses deep `strip_notes` looks; a part nested deeper is kept unchanged.
const MAX_NOTE_DEPTH: usize = 8;

/// `s` with the notes of every parenthesis at any depth up to `MAX_NOTE_DEPTH` removed.
fn strip_nested(s: &str, level: usize) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('(') {
        let mut depth = 0i32;
        let close = rest[open..].char_indices().find_map(|(i, c)| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            (depth == 0).then_some(open + i)
        });
        let body = &rest[open + 1..close.unwrap_or(rest.len())];
        // `to(f32)` is a call, not a note.
        let call = !rest[..open].is_empty() && !rest[..open].ends_with(char::is_whitespace);
        let kept = if call {
            body.to_owned()
        } else {
            strip_parts(body, level)
        };
        out.push_str(&rest[..open]);
        if kept == body {
            out.push_str(&rest[open..close.map_or(rest.len(), |c| c + 1)]);
        } else if kept.is_empty() {
            out.truncate(out.trim_end().len());
        } else {
            out.push('(');
            out.push_str(&kept);
            if close.is_some() {
                out.push(')');
            }
        }
        rest = close.map_or("", |c| &rest[c + 1..]);
    }
    out.push_str(rest);
    out
}

/// `body` without its parts that are notes, each kept part with the separator before it. A part
/// holding a parenthesis is stripped in turn, and goes when nothing but a note is left of it.
fn strip_parts(body: &str, level: usize) -> String {
    let mut out = String::new();
    let (mut depth, mut start, mut sep) = (0i32, 0, "");
    let bytes = body.as_bytes();
    for i in 0..=bytes.len() {
        let next = match bytes.get(i) {
            Some(b'(') => {
                depth += 1;
                continue;
            }
            Some(b')') => {
                depth -= 1;
                continue;
            }
            Some(b';') if depth == 0 => "; ",
            Some(b',') if depth == 0 => ", ",
            Some(_) => continue,
            None => "",
        };
        let part = body[start..i].trim();
        let part = if part.contains('(') && level < MAX_NOTE_DEPTH && !is_note(part) {
            strip_nested(part, level + 1)
        } else {
            part.to_owned()
        };
        let part = part.trim();
        if !part.is_empty() && !is_note(part) {
            if !out.is_empty() {
                out.push_str(sep);
            }
            out.push_str(part);
        }
        (start, sep) = (i + 1, next);
    }
    out
}

/// Whether `part` is a note: `decision ..`, `split from ..`, `CANON ..`, a renumbering row
/// (`r7 ..`), or ids only.
fn is_note(part: &str) -> bool {
    ["decision ", "decisions ", "split from ", "CANON "]
        .iter()
        .any(|p| part.starts_with(p))
        || is_id_link(part)
        || part.split_whitespace().next().is_some_and(is_round)
        || (!part.is_empty() && part.split_whitespace().all(is_id))
}

/// A decision, question or audit id (`Q174`, `H19`, `K3`, `r2`, `R3-D1`, `N14-C82`). A diagnostic
/// code has five digits and a type name such as `f32` is lower case; neither is one.
fn is_id(word: &str) -> bool {
    let numbered = |w: &str| {
        let digits = w.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let letters = w.len() - digits.len();
        (1..=2).contains(&letters)
            && (1..=4).contains(&digits.len())
            && digits.bytes().all(|b| b.is_ascii_digit())
    };
    is_task_id(word)
        || is_round(word)
        || (numbered(word) && word.starts_with(|c: char| c.is_ascii_uppercase()))
        || word
            .split_once('-')
            .is_some_and(|(a, b)| (a == "U" || numbered(a)) && numbered(b))
}

/// A markdown link whose text is a decision id, `[N14-L763](DECISIONS.md#n14-l763)`.
fn is_id_link(part: &str) -> bool {
    part.strip_prefix('[')
        .and_then(|p| p.split_once("]("))
        .is_some_and(|(text, _)| is_id(text))
}

/// A renumbering round, `r2`.
fn is_round(word: &str) -> bool {
    word.strip_prefix('r')
        .is_some_and(|d| (1..=2).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()))
}

/// A decision id of a numbered task, whole token: `N`, task digits, `-`, one upper-case letter
/// and row digits, such as `N14-L358`. `N14-Table`, `N14-L` and `N14-L7x` are not ids.
fn is_task_id(word: &str) -> bool {
    word.strip_prefix('N')
        .and_then(|w| w.split_once('-'))
        .is_some_and(|(task, row)| {
            let digits = row.strip_prefix(|c: char| c.is_ascii_uppercase());
            !task.is_empty()
                && task.bytes().all(|b| b.is_ascii_digit())
                && digits.is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
}

/// A word of running text that is a task id once one trailing `.`, `,`, `;` or `)` is dropped.
fn is_task_id_word(word: &str) -> bool {
    is_task_id(word.strip_suffix(['.', ',', ';', ')']).unwrap_or(word))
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

/// The content of the quoted string `s` starts with. A quote inside a code span or written
/// `\"` does not end it.
fn quoted(s: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    let mut chars = s[1..].chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'"') => {
                out.push('"');
                chars.next();
                continue;
            }
            '`' => in_code = !in_code,
            '"' if !in_code => break,
            _ => {}
        }
        out.push(c);
    }
    out
}
