//! Every source file under `conformance/**` is a parse corpus.
//!
//! Lossless (`print(parse(b)) == b`) must hold for every file. A file must parse with no
//! diagnostic unless it is the `refuse/` workspace of a stage-1 case, or it is listed in
//! `tests/corpus_baseline.tsv` (path, then the reason); a baseline entry that parses clean is
//! itself a failure, so the baseline only shrinks.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use regolith_syntax::{LineIndex, Product, parse};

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

fn baseline() -> BTreeMap<String, String> {
    let text = include_str!("corpus_baseline.tsv");
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (p, why) = l.split_once('\t').unwrap_or((l, ""));
            (p.trim().to_owned(), why.trim().to_owned())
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
        let rel = path
            .strip_prefix(&root)
            .unwrap()
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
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
        if stage1 {
            let first = r
                .diagnostics
                .first()
                .map(|d| d.render(&LineIndex::new(&src)));
            println!(
                "stage-1 refuse {rel}: {}",
                first
                    .as_deref()
                    .unwrap_or("parses (refusal needs the full PEG or a CST check)")
            );
        }
        let fails = !r.diagnostics.is_empty() && !stage1;
        if fails {
            failing += 1;
        }
        match (fails, base.contains_key(&rel)) {
            (true, false) => {
                let ix = LineIndex::new(&src);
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
