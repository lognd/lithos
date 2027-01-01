//! The flat board (cuprite 7.3, decision N14-M255): a modular board and the flat board it means
//! have one `board_netlist`. For each directory of `tests/twins`, `modular.cup` and `flat.cup`
//! give the same values, order of members and bonds included, when `__` in a name of `flat.cup`
//! is read as `.`; `h_phys` and the hash of the source aside. Both print the same findings.

use std::fs;
use std::path::{Path, PathBuf};

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_carry::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The facet packages of a twin: the shared fixtures, and for an `x_` twin those of its example.
fn packages(twin: &str) -> Vec<(String, String)> {
    let mut dirs = Vec::new();
    if let Some(example) = twin.strip_prefix("x_") {
        dirs.push(root().join("examples").join(example).join("pkgs"));
    }
    dirs.push(root().join("conformance/cuprite/_fixtures/pkgs"));
    let mut out = Vec::new();
    for dir in dirs {
        for e in fs::read_dir(&dir).expect("package dir") {
            let p = e.expect("entry").path();
            let facets = p.join("facets.cupp");
            if let Ok(text) = fs::read_to_string(&facets) {
                let name = p.file_name().expect("name").to_string_lossy().into_owned();
                if !out.iter().any(|(n, _)| *n == name) {
                    out.push((name, text));
                }
            }
        }
    }
    out.sort();
    out
}

fn compile(twin: &str, file: &str) -> Result<Compiled, Failure> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/twins")
        .join(twin);
    let text = fs::read_to_string(dir.join(file)).expect("twin source");
    let pk = packages(twin);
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
    let path = format!("src/{file}");
    compile_board(
        Source {
            path: &path,
            text: &text,
        },
        &facets,
    )
}

/// Every leaf of a value with its path; lists keep their order, maps are read by name.
fn leaves(v: &Value, at: &str, dot: bool, out: &mut Vec<(String, String)>) {
    let rename = |s: &str| {
        if dot {
            s.replace("__", ".")
        } else {
            s.to_owned()
        }
    };
    match v {
        Value::Map(m) => {
            for (k, x) in m {
                leaves(x, &format!("{at}/{}", rename(k)), dot, out);
            }
        }
        Value::List(l) => {
            for (i, x) in l.iter().enumerate() {
                leaves(x, &format!("{at}/{i}"), dot, out);
            }
        }
        Value::Leaf(l) => out.push((at.to_owned(), rename(l.text()))),
    }
}

/// The values of a compiled board with their paths, `h_phys` and the source hash left out;
/// `dot` reads `__` as `.`.
fn printed(c: &Compiled, dot: bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (k, v) in c.carry.values().expect("values").iter() {
        if k.contains("h_phys") || k.contains("source") || k.contains("hash") {
            continue;
        }
        leaves(v, k, dot, &mut out);
    }
    out.sort();
    out
}

/// The names a module adds for what it says; the flat twin has no module to say them.
fn is_module_word(name: &str) -> bool {
    name.starts_with("port_bands:") || name.starts_with("proves:")
}

fn findings(c: &Compiled) -> String {
    let skipped: Vec<&String> = c.skipped.iter().filter(|s| !is_module_word(s)).collect();
    format!("{:?} {:?} {:?}", skipped, c.notes, c.erc)
}

#[test]
fn twins_have_one_netlist() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/twins");
    let mut twins: Vec<String> = fs::read_dir(&dir)
        .expect("twins")
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    twins.sort();
    assert_eq!(twins.len(), 38, "{twins:?}");
    let mut bad = Vec::new();
    for t in &twins {
        let (modular, flat) = (compile(t, "modular.cup"), compile(t, "flat.cup"));
        let (Ok(m), Ok(f)) = (&modular, &flat) else {
            let side = |r: &Result<Compiled, Failure>| r.as_ref().err().map(|e| format!("{e:?}"));
            bad.push(format!(
                "{t}: a side does not compile: {:?} / {:?}",
                side(&modular),
                side(&flat)
            ));
            continue;
        };
        if printed(m, false) != printed(f, true) {
            bad.push(format!("{t}: the netlists differ"));
        } else if findings(m) != findings(f).replace("__", ".") {
            bad.push(format!(
                "{t}: the findings differ\n  {}\n  {}",
                findings(m),
                findings(f).replace("__", ".")
            ));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
