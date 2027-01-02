//! A quartzite task keeps a value from release to release with `static` (`static on: bool = false;`),
//! never with the old storage keyword `state` (release 1 row B4, decision N14-M252; the parser refuses
//! the old word as `Q20322 storage_keyword_state`). This walks the spec, the corpus, the examples and
//! the crates and fails on the old spelling, so the respell stays done. The galena register word `state`
//! and the state bracket `Type[State]` are other things and are not read here: a galena path is skipped.
//! The places that keep the old spelling on purpose (a refusal quoted in a rule or a case) are the
//! list below; each says why.

use std::fs;
use std::path::{Path, PathBuf};

/// Lines that quote the refused old spelling on purpose: (file name, text that identifies the line).
const KEEP: &[(&str, &str)] = &[
    // the Q20322 refusal case and its card quote the old form
    ("card.md", "Q20322 storage_keyword_state"),
    ("main.qz", "// refused: the old storage keyword"),
    // the stage 1 refusal of a top-level `state` quotes the old form
    ("card.md", "state count: u16 = 0;"),
    ("main.qz", "state count: u16 = 0;"),
    // the rows that name the refused word
    ("DECISIONS.md", "N14-M252"),
    // galena rows and earlier decision rows keep the spelling they were decided in
    ("DECISIONS.md", "id=\"ga-46\""),
    ("DECISIONS.md", "id=\"n14-q189\""),
    ("DECISIONS.md", "id=\"n14-l703\""),
    ("CODES.md", "G50401 output_unregistered"),
    ("card.md", "task t() { state on: bool = false; }"),
    ("3_a_retired_spellings.md", ""),
    ("3_7_per_language_idioms.md", "state phase"),
    ("3_7_per_language_idioms.md", "state led_r"),
    ("DECISIONS.md", "state it:"),
    ("DECISIONS.md", "state record:"),
    ("3_3_declaration_grammar.md", "state after:"),
    ("11_6_bench_flow.md", "state first:"),
    ("keywords.tsv", "`state x: T noreset"),
    ("01_rules.md", "state unknown:"),
    ("00_12_6_cards.md", "state unknown:"),
    ("06_20_6_program_modes.md", "state included:"),
    ("stateform.rs", "/// A state name:"),
    ("stateform.rs", "\"state count: u16 = 0;\""),
    ("keywords.md", "galena"),
    ("CODES.md", "Q20322 storage_keyword_state"),
    (
        "01_q20001_tier_type_feature_not_in_tier_type_or_uni.md",
        "Q20322 storage_keyword_state",
    ),
    // the parser's own refusal tests and the doc of the module that reads the form
    ("diag.rs", "task old() {{ state on: bool = false; }}"),
    ("stateform.rs", "state on: bool"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut es: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    es.sort();
    for p in es {
        if p.ends_with("1.0") {
            continue; // tools/reference_grammar.py reads the pages of 1.0
        }
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The old spellings on one line: the word `state`, a lower-case name, then `:` or `=`.
fn old_spellings(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut hits = Vec::new();
    let mut from = 0;
    while let Some(i) = line[from..].find("state") {
        let s = from + i;
        let mut k = s + 5;
        from = k;
        if s > 0 && (is_word(b[s - 1]) || b[s - 1] == b'.') {
            continue;
        }
        let ws = k;
        while k < b.len() && b[k].is_ascii_whitespace() {
            k += 1;
        }
        if k == ws || k >= b.len() || !(b[k].is_ascii_lowercase() || b[k] == b'_') {
            continue;
        }
        while k < b.len() && is_word(b[k]) {
            k += 1;
        }
        while k < b.len() && b[k].is_ascii_whitespace() {
            k += 1;
        }
        if k < b.len() && (b[k] == b':' || b[k] == b'=') {
            hits.push(line[s..=k].to_string());
        }
    }
    hits
}

fn scan(files: &[PathBuf], exts: &[&str], skip: &[&str]) -> Vec<String> {
    let mut bad = Vec::new();
    for p in files {
        let shown = p.display().to_string();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !exts.contains(&ext) || skip.contains(&name) || shown.to_lowercase().contains("galena") {
            continue;
        }
        let Ok(text) = fs::read_to_string(p) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            if KEEP
                .iter()
                .any(|(f, needle)| *f == name && line.contains(needle))
            {
                continue;
            }
            for h in old_spellings(line) {
                bad.push(format!("{shown}:{}: {h}", n + 1));
            }
        }
    }
    bad
}

fn tree(rel: &str) -> Vec<PathBuf> {
    let mut v = Vec::new();
    walk(&root().join(rel), &mut v);
    v
}

#[test]
fn the_scan_sees_the_old_spelling() {
    assert_eq!(
        old_spellings("task t() { state on: bool = false; }").len(),
        1
    );
    assert_eq!(old_spellings("    state c: u8 wrap = 0;").len(), 1);
    assert!(old_spellings("task t() { static on: bool = false; }").is_empty());
    assert!(old_spellings("the state of the part").is_empty());
    assert!(old_spellings("let restate x = 1;").is_empty());
}

#[test]
fn spec_storage_is_static() {
    let bad = scan(&tree("docs/spec"), &["md", "txt", "tsv"], &[]);
    assert!(
        bad.is_empty(),
        "old storage keyword in the spec:\n{}",
        bad.join("\n")
    );
}

#[test]
fn corpus_and_examples_storage_is_static() {
    let mut files = tree("conformance");
    files.extend(tree("examples"));
    files.push(root().join("README.md"));
    let bad = scan(&files, &["qz", "qzp", "qzf", "md", "txt", "toml"], &[]);
    assert!(
        bad.is_empty(),
        "old storage keyword in the corpus:\n{}",
        bad.join("\n")
    );
}

#[test]
fn crate_and_tool_storage_is_static() {
    let mut files = tree("crates");
    files.extend(tree("tools"));
    let bad = scan(&files, &["rs", "py"], &["static_spelling.rs"]);
    assert!(
        bad.is_empty(),
        "old storage keyword in crates and tools:\n{}",
        bad.join("\n")
    );
}
