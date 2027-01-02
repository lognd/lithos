//! Every source file under `conformance/**` is a parse corpus.
//!
//! Lossless (`print(parse(b)) == b`) must hold for every file. A file must parse with no
//! diagnostic unless it is the `refuse/` workspace of a stage-1 case, it carries a `//~ <code>`
//! line, or it is listed in `tests/corpus_baseline.tsv` (path, then the reason); a baseline
//! entry that parses clean is itself a failure, so the baseline only shrinks.
//!
//! When the expected code is one this crate emits ([`SYNTAX_CODES`]), the first diagnostic must
//! be that code: at the `[[refuse]]` `at` position of a stage-1 case, on the `//~` line of an
//! annotated source.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use regolith_syntax::{Level, LineIndex, Product, SYNTAX_CODES, parse};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Product::from_extension)
            .is_some()
        {
            out.push(p);
        }
    }
}

/// True when `rel` lies in the `refuse/` workspace of a case whose `expect.toml` says `stage = 1`.
fn stage1_refuse(path: &Path) -> bool {
    let Some(case) = path
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "refuse"))
        .and_then(Path::parent)
    else {
        return false;
    };
    fs::read_to_string(case.join("expect.toml")).is_ok_and(|t| {
        t.lines()
            .any(|l| l.split_whitespace().collect::<String>() == "stage=1")
    })
}

/// The case's primary code and its first `at` (`<path>:<line>:<col>`), from `expect.toml`.
fn case_expect(path: &Path) -> Option<(String, String)> {
    let case = path
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "refuse"))
        .and_then(Path::parent)?;
    let t = fs::read_to_string(case.join("expect.toml")).ok()?;
    let val = |key: &str| {
        t.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_owned())
        })
    };
    Some((val("code")?, val("at")?))
}

/// The first `//~ <code>` annotation of `src`: its code and 1-based line.
fn annotation(src: &str) -> Option<(String, u32)> {
    src.lines().zip(1u32..).find_map(|(l, n)| {
        let (_, rest) = l.split_once("//~")?;
        let code = rest.split_whitespace().next()?;
        (code != "clean").then(|| (code.to_owned(), n))
    })
}

/// Stage-1 cases whose code is a syntax code but whose refusal the quartzite front raises on a
/// well-formed type (its tests hold them): this parser rightly accepts the file.
const HELD_BY_THE_FRONT: &[&str] = &["R10201_syntax_unexpected__fixed_fraction_over_width"];

fn ours(code: &str) -> bool {
    SYNTAX_CODES.iter().any(|(c, _)| *c == code)
}

fn baseline() -> BTreeMap<PathBuf, String> {
    let text = include_str!("corpus_baseline.tsv");
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (p, why) = l.split_once('\t').unwrap_or((l, ""));
            (PathBuf::from(p.trim()), why.trim().to_owned())
        })
        .collect()
}

#[test]
fn conformance_sources_parse() {
    let root = repo_root();
    let mut files = Vec::new();
    walk(&root.join("conformance"), &mut files);
    files.sort();
    assert!(
        files.len() > 500,
        "corpus not found under {}",
        root.display()
    );
    let base = baseline();
    let mut problems = Vec::new();
    let mut failing = 0usize;
    for path in &files {
        let rel_path = path.strip_prefix(&root).unwrap();
        let rel = rel_path.display();
        let Ok(src) = fs::read_to_string(path) else {
            problems.push(format!("{rel}: not UTF-8"));
            continue;
        };
        let product = path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Product::from_extension);
        let r = parse(&src, product);
        if r.cst.print(&src) != src {
            problems.push(format!("{rel}: print(parse(b)) != b"));
        }
        let stage1 = stage1_refuse(path);
        let ix = LineIndex::new(&src);
        let first = r.diagnostics.first();
        let first_at = first.map(|d| ix.line_col(d.span.start));
        if stage1 {
            println!(
                "stage-1 refuse {rel}: {}",
                first.map_or_else(
                    || "parses (refusal needs the full PEG or a CST check)".to_owned(),
                    |d| d.render(&ix)
                )
            );
            let held = HELD_BY_THE_FRONT
                .iter()
                .any(|c| path.components().any(|p| p.as_os_str() == *c));
            if let Some((code, at)) = case_expect(path).filter(|(c, _)| ours(c) && !held) {
                let got = first.zip(first_at).map(|(d, lc)| {
                    let file = path.file_name().unwrap().to_string_lossy().into_owned();
                    (d.code.to_owned(), format!("{file}:{}:{}", lc.line, lc.col))
                });
                let want_pos = at.rsplit('/').next().unwrap_or(&at).to_owned();
                if got.as_ref() != Some(&(code.clone(), want_pos.clone())) {
                    problems.push(format!("{rel}: expected {code} at {want_pos}, got {got:?}"));
                }
            }
        }
        let annotated = annotation(&src);
        if let Some((code, line)) = annotated.as_ref().filter(|(c, _)| ours(c)) {
            let got = first
                .zip(first_at)
                .map(|(d, lc)| (d.code.to_owned(), lc.line));
            if got.as_ref() != Some(&(code.clone(), *line)) {
                problems.push(format!("{rel}: `//~ {code}` on line {line}, got {got:?}"));
            }
            continue;
        }
        // a `report`-level finding (R10107) does not refuse the file
        let fails = r.diagnostics.iter().any(|d| d.level() == Level::Error) && !stage1;
        if fails {
            failing += 1;
        }
        match (fails, base.contains_key(rel_path)) {
            (true, false) => {
                problems.push(format!("{rel}:{}", r.diagnostics[0].render(&ix)));
            }
            (false, true) => problems.push(format!(
                "{rel}: in the baseline but parses clean; delete the entry"
            )),
            _ => {}
        }
    }
    println!(
        "corpus: {} files, {failing} failing (baseline {})",
        files.len(),
        base.len()
    );
    assert!(
        problems.is_empty(),
        "{} corpus problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
