//! The five rules of a wire (cuprite 7.3 "Two sides of one wire", decision N14-M254), read scope
//! by scope: 214 small boards of `data/wires.txt`, each with every finding it deserves, and the
//! refuse sides of the cases that own those rules.
//!
//! A board of the file is headed `=== <id> <line>:<col> <CODE>; ..` (the findings it deserves,
//! by place) or `=== <id> accepted`. The first finding the compiler prints must be one of them,
//! with its place; an accepted board gets none of the codes of the five rules.

use std::fs;
use std::path::{Path, PathBuf};

use cuprite_board::compile_board;
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const WIRES: &str = include_str!("data/wires.txt");

/// The codes of the five rules of a wire.
const RULES: [&str; 8] = [
    "C50101", "C50201", "C50401", "C53133", "C53136", "C53138", "C53139", "C53140",
];

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/cuprite")
}

/// Every package of the shared fixtures, as `(name, text)`.
fn packages() -> Vec<(String, String)> {
    let dir = corpus().join("_fixtures/pkgs");
    let mut out: Vec<(String, String)> = fs::read_dir(&dir)
        .expect("fixture packages")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("facets.cupp").is_file())
        .map(|p| {
            let name = p.file_name().expect("name").to_string_lossy().into_owned();
            let text = fs::read_to_string(p.join("facets.cupp")).expect("facets");
            (name, text)
        })
        .collect();
    out.sort();
    out
}

/// One board of the file: its id, what it deserves (`None` is accepted) and its text.
struct Case {
    id: String,
    wants: Option<Vec<(u64, u64, String)>>,
    text: String,
}

fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    for line in WIRES.lines() {
        if let Some(head) = line.strip_prefix("=== ") {
            let mut words = head.split_whitespace();
            let id = words.next().expect("id").to_owned();
            let rest: Vec<&str> = words.collect();
            let wants = if rest == ["accepted"] {
                None
            } else {
                let joined = rest.join(" ");
                Some(
                    joined
                        .split(';')
                        .map(|f| {
                            let mut w = f.split_whitespace();
                            let at = w.next().expect("place");
                            let (l, c) = at.split_once(':').expect("line:col");
                            let code = w.next().expect("code").to_owned();
                            (l.parse().expect("line"), c.parse().expect("col"), code)
                        })
                        .collect(),
                )
            };
            out.push(Case {
                id,
                wants,
                text: String::new(),
            });
        } else if let Some(last) = out.last_mut() {
            last.text.push_str(line);
            last.text.push('\n');
        }
    }
    out
}

/// What compiling one board came to: the code and place of its first finding, or a word.
fn first_finding(text: &str, pk: &[(String, String)]) -> String {
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(n, t)| {
            (
                n.as_str(),
                Source {
                    path: n.as_str(),
                    text: t.as_str(),
                },
            )
        })
        .collect();
    let src = Source {
        path: "src/board.cup",
        text,
    };
    match compile_board(src, &facets) {
        Ok(_) => "accepted".to_owned(),
        Err(Failure::NotBuilt {
            what, line, col, ..
        }) => format!("not built {line}:{col} {what}"),
        Err(Failure::User(ds)) => {
            let j = render_json(&ds[0], Registry::builtin()).expect("registered");
            // the older `from [..]` rule of E4 (note or_entry_not_diode) is not one of the five
            let older = j.to_string().contains("or_entry_not_diode");
            format!(
                "{}:{} {}{}",
                j["span"]["line"],
                j["span"]["col"],
                j["code"].as_str().unwrap_or_default(),
                if older { " (or_entry_not_diode)" } else { "" }
            )
        }
    }
}

#[test]
fn wires_txt_agrees() {
    let pk = packages();
    let all = cases();
    assert_eq!(all.len(), 214, "boards of wires.txt");
    let mut bad = Vec::new();
    for case in &all {
        let got = first_finding(&case.text, &pk);
        let ok = match &case.wants {
            None => !RULES.iter().any(|c| got.ends_with(c)),
            Some(list) => list
                .iter()
                .any(|(l, c, code)| got == format!("{l}:{c} {code}")),
        };
        if !ok {
            bad.push(format!("{}: got `{got}`, wants {:?}", case.id, case.wants));
        }
    }
    assert!(bad.is_empty(), "{} of 214:\n{}", bad.len(), bad.join("\n"));
}
