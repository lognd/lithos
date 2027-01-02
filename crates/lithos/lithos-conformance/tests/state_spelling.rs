//! A handle's state stands in `[..]` after the type (`Flash[Locked]`), never in `<..>` (`Flash<Locked>`).
//! This walks the spec, the corpus, the examples and the crate tests and fails on the old spelling, so the
//! respell stays done. The places that keep the old spelling on purpose (a refusal quoted in a rule, the
//! parser's own refusal tests) are the two lists below; each says why.

use std::fs;
use std::path::{Path, PathBuf};

/// Handle types and their states (the table of the respell, from every `resource` declaration).
const STATES: &[(&str, &[&str])] = &[
    (
        "Flash",
        &[
            "Locked",
            "Unlocked",
            "Dead",
            "Erasing",
            "Busy",
            "Programming",
            "OptionsOpen",
        ],
    ),
    ("Transfer", &["Running", "Done"]),
    ("Spi", &["Gated", "Clocked"]),
    ("I2c", &["Gated", "Clocked", "Ready"]),
    ("Adc", &["Gated", "Clocked", "Calibrated"]),
    ("Rail", &["Off", "Rising", "Ramping", "On"]),
    ("Part", &["Unpowered", "Settling", "Ready"]),
    ("Fpga", &["Unconfigured", "Configured"]),
    ("Sm", &["Empty", "Loaded"]),
    ("Frame", &["Owned", "Stale"]),
    ("Valve", &["Closed", "Opening", "Open", "Fault"]),
    ("Dma", &["CpuOwned", "DeviceOwned"]),
    ("Gate", &["Closed", "Open"]),
    ("Pump", &["Idle", "Priming", "Running"]),
];

/// Lines that quote the refused old spelling on purpose: (file name, text that identifies the line).
const KEEP: &[(&str, &str)] = &[
    // the release row that refuses `Flash<Locked>`
    ("DECISIONS.md", "<a id=\"r2-01\"></a>"),
    // CST check 16 names `Flash<Locked>` as a form stage 1 does not read
    ("grammar.ebnf.md", "16. State bracket exits"),
    // the release rows that refuse a state in angle brackets (Q20311 state_in_angle_brackets)
    ("CODES.md", "Q20311 state_in_angle_brackets"),
    (
        "01_q20001_tier_type_feature_not_in_tier_type_or_uni.md",
        "Q20311 state_in_angle_brackets",
    ),
    ("card.md", "`Valve<Closed -> Open>` is already"),
    ("card.md", "fn pick(a: Flash<Locked>) { }"),
    ("main.qz", "fn pick(a: Flash<Locked>) { }"),
    ("diag.rs", "fn pick(a: Flash<Locked>) {{ }}"),
    ("diag.rs", "fn pick(a: &mut Flash<Locked>) {{ }}"),
    ("diag.rs", "fn pick(a: Valve<Closed | Open>) {{ }}"),
    ("diag.rs", "fn pick(a: Adc<Calibrated>) {{ }}"),
    ("diag.rs", "fn pick(a: Frame<Owned>) {{ }}"),
    ("diag.rs", "fn pick(a: Frame<Stale>) {{ }}"),
    ("card.md", "(`Frame<Owned>`)"),
    ("main.qz", "fn pick2(a: Frame<Owned>) { }"),
    ("main.qz", "fn pick3(a: Frame<Stale>) { }"),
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

/// Index of the `>` closing the `<` at `open`, on one line; `->` and `=>` are not closers.
fn close(b: &[u8], open: usize) -> Option<usize> {
    let mut d = 0usize;
    for (k, &c) in b.iter().enumerate().skip(open) {
        match c {
            b'\n' => return None,
            b'<' => d += 1,
            b'>' if k > 0 && b[k - 1] != b'-' && b[k - 1] != b'=' => {
                d -= 1;
                if d == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

fn split_top(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut d) = (Vec::new(), String::new(), 0i32);
    let b = s.as_bytes();
    for (k, c) in s.char_indices() {
        match c {
            '(' | '[' | '<' => d += 1,
            ')' | ']' => d -= 1,
            '>' if k > 0 && b[k - 1] != b'-' => d -= 1,
            _ => {}
        }
        if c == ',' && d == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn is_state_arg(a: &str, states: &[&str]) -> bool {
    let a = a.replace("\\|", "|");
    if a == "_" || a.contains("->") || a.starts_with("on ") {
        return true;
    }
    let parts: Vec<&str> = a.split('|').map(str::trim).collect();
    !parts.is_empty() && parts.iter().all(|p| states.contains(p))
}

/// The old spellings on one line: `Head<..>` with a state clause among its arguments.
fn old_spellings(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut hits = Vec::new();
    for (head, states) in STATES {
        let mut from = 0;
        while let Some(i) = line[from..].find(head) {
            let s = from + i;
            from = s + head.len();
            let before_ok = s == 0 || !(b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_');
            if !before_ok || b.get(from) != Some(&b'<') {
                continue;
            }
            let Some(e) = close(b, from) else { continue };
            let args = split_top(&line[from + 1..e]);
            if args.iter().any(|a| is_state_arg(a, states)) {
                hits.push(line[s..=e].to_string());
            }
        }
    }
    hits
}

fn scan(files: &[PathBuf], exts: &[&str], skip: &[&str]) -> Vec<String> {
    let mut bad = Vec::new();
    for p in files {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !exts.contains(&ext) || skip.contains(&name) {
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
                bad.push(format!("{}:{}: {h}", p.display(), n + 1));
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
    assert_eq!(old_spellings("let a: Flash<Locked> = x;").len(), 1);
    assert_eq!(old_spellings("&mut Valve<Closed -> Opening>").len(), 1);
    assert_eq!(old_spellings("Rail<Off | Rising | On>").len(), 1);
    assert!(old_spellings("let a: Flash[Locked] = x;").is_empty());
    assert!(old_spellings("let a: Transfer<T>[Running] = x;").is_empty());
    assert!(old_spellings("Transfer<Vec<u8>>[Running -> Done]").is_empty());
}

#[test]
fn spec_states_stand_in_square_brackets() {
    let bad = scan(&tree("docs/spec"), &["md", "txt", "tsv"], &[]);
    assert!(
        bad.is_empty(),
        "old state spelling in the spec:\n{}",
        bad.join("\n")
    );
}

#[test]
fn corpus_and_examples_states_stand_in_square_brackets() {
    let mut files = tree("conformance");
    files.extend(tree("examples"));
    let bad = scan(
        &files,
        &[
            "qz", "qzp", "qzf", "md", "txt", "toml", "cup", "gln", "hem", "flu",
        ],
        &[],
    );
    assert!(
        bad.is_empty(),
        "old state spelling in the corpus:\n{}",
        bad.join("\n")
    );
}

#[test]
fn crate_tests_states_stand_in_square_brackets() {
    // regolith-syntax tests/expr.rs holds the stage 1 refusals of the old spelling on purpose.
    let bad = scan(&tree("crates"), &["rs"], &["expr.rs", "state_spelling.rs"]);
    let bad: Vec<_> = bad
        .into_iter()
        .filter(|l| l.contains("/tests/") || l.contains("\\tests\\"))
        .collect();
    assert!(
        bad.is_empty(),
        "old state spelling in crate tests:\n{}",
        bad.join("\n")
    );
}
