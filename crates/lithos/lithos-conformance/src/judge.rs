//! The diagnostic-case pass rule (lithos 11.11, Runner rule).
//!
//! The refuse run passes when, for each `[[refuse]]` entry, exactly one diagnostic has that code,
//! slug and emitter, starts at `at`, contains every `message_contains` entry in its rendered
//! message (message plus fix-it text) and carries every `witness` field with an equal value; it
//! emits no other diagnostic of level `error` or `report` outside `also_allow` and
//! `accept.allow`; and it exits by the exit class of what it raised (lithos 10.1). The accept
//! run passes when it emits no diagnostic with a code of the `[[refuse]]` entries and every
//! other `error` or `report` code it emits is listed in `accept.allow`. Level `off` is ignored.

use lithos_protocol::{Diagnostic, Severity};

use crate::exit::expected_exit;
use crate::stanza::{Stanza, parse_at};
use crate::stream::Record;

/// One run of the verb: its exit code and its record stream.
#[derive(Debug, Clone, PartialEq)]
pub struct RunOutput {
    /// The process exit code.
    pub exit: i32,
    /// The parsed stream.
    pub records: Vec<Record>,
}

impl RunOutput {
    /// The diagnostics of level `error` or `report`.
    fn findings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.records.iter().filter_map(|r| match r {
            Record::Diagnostic(d) if d.severity != Severity::Off => Some(d),
            _ => None,
        })
    }
}

/// The rendered message the substrings are searched in: the message, then the fix-it text.
fn rendered(d: &Diagnostic) -> String {
    match &d.fixit {
        Some(f) => format!("{}\n{}", d.message, f.text),
        None => d.message.clone(),
    }
}

/// A TOML witness value as the printer renders it: strings bare, scalars as written; an array or
/// table (which no witness field holds) in debug form, so it never equals a rendered value.
fn render_toml(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => f.to_string(),
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Datetime(d) => d.to_string(),
        other => format!("{other:?}"),
    }
}

/// Why `d` does not match entry `i` of `stanza`; empty when it matches.
fn mismatches(stanza: &Stanza, i: usize, d: &Diagnostic) -> Vec<String> {
    let entry = &stanza.refuse[i];
    let (_, slug) = stanza.refuse_code(i);
    let mut why = Vec::new();
    if d.slug != slug {
        why.push(format!("slug `{}`, expected `{slug}`", d.slug));
    }
    if d.emitter != stanza.emitter {
        why.push(format!(
            "emitter {}, expected `{}`",
            d.emitter
                .as_deref()
                .map_or("absent".to_owned(), |e| format!("`{e}`")),
            stanza.emitter.as_deref().unwrap_or_default()
        ));
    }
    match (parse_at(&entry.at), &d.span) {
        (Some(at), Some(span)) => {
            let file = span.file.replace('\\', "/");
            if (file.as_str(), span.line, span.col) != (at.path.as_str(), at.line, at.col) {
                why.push(format!(
                    "span starts at {file}:{}:{}, expected {}",
                    span.line, span.col, entry.at
                ));
            }
        }
        (_, None) => why.push(format!("no span, expected {}", entry.at)),
        (None, Some(_)) => why.push(format!("unparsable at `{}`", entry.at)),
    }
    let text = rendered(d);
    for needle in &entry.message_contains {
        if !text.contains(needle.as_str()) {
            why.push(format!("message lacks `{needle}`"));
        }
    }
    for (key, want) in &entry.witness {
        let want = render_toml(want);
        match d.witness.as_ref().and_then(|w| w.get(key)) {
            Some(got) if *got == want => {}
            Some(got) => why.push(format!("witness {key} = `{got}`, expected `{want}`")),
            None => why.push(format!("witness {key} absent, expected `{want}`")),
        }
    }
    why
}

/// Judge a diagnostic case: every failure as one message; empty when the case passes.
pub fn judge_diagnostic(stanza: &Stanza, refuse: &RunOutput, accept: &RunOutput) -> Vec<String> {
    let mut fails = Vec::new();
    let found: Vec<&Diagnostic> = refuse.findings().collect();
    let mut used = vec![false; found.len()];
    let tolerated = |code: &str| {
        stanza.also_allow.iter().any(|c| c == code)
            || stanza
                .accept
                .as_ref()
                .is_some_and(|a| a.allow.iter().any(|c| c == code))
    };

    for i in 0..stanza.refuse.len() {
        let (code, _) = stanza.refuse_code(i);
        let candidates: Vec<usize> = (0..found.len())
            .filter(|&j| !used[j] && found[j].code == code)
            .collect();
        let matching: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&j| mismatches(stanza, i, found[j]).is_empty())
            .collect();
        match matching.as_slice() {
            [j] => used[*j] = true,
            [] => match candidates.first() {
                None => fails.push(format!("refuse: no {code} diagnostic (entry {})", i + 1)),
                Some(&j) => {
                    used[j] = true;
                    let why = mismatches(stanza, i, found[j]).join("; ");
                    fails.push(format!(
                        "refuse: {code} (entry {}) does not match: {why}",
                        i + 1
                    ));
                }
            },
            more => {
                for &j in more {
                    used[j] = true;
                }
                fails.push(format!(
                    "refuse: {code} (entry {}) emitted {} times, expected exactly once",
                    i + 1,
                    more.len()
                ));
            }
        }
    }
    for (j, d) in found.iter().enumerate() {
        if !used[j] && !tolerated(&d.code) {
            fails.push(format!(
                "refuse: unexpected {} {} at level {:?}",
                d.code, d.slug, d.severity
            ));
        }
    }
    let want_exit = expected_exit(&refuse.records);
    if refuse.exit != want_exit {
        fails.push(format!(
            "refuse: exit {}, expected {want_exit} by exit class",
            refuse.exit
        ));
    }

    let allow: &[String] = stanza.accept.as_ref().map_or(&[], |a| a.allow.as_slice());
    for d in accept.findings() {
        if (0..stanza.refuse.len()).any(|i| stanza.refuse_code(i).0 == d.code) {
            fails.push(format!("accept: still emits {} {}", d.code, d.slug));
        } else if !allow.contains(&d.code) {
            fails.push(format!(
                "accept: unexpected {} {} at level {:?}",
                d.code, d.slug, d.severity
            ));
        }
    }
    fails
}
