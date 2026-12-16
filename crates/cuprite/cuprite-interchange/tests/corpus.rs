//! The layout cases of the cuprite corpus (C53603, C53605) run through `compile_board` and
//! `compare`: a refuse side must raise exactly the case's code at its `at` with every
//! `message_contains` entry in the message; the accept side must compare clean.
//! A side is `src/board.cup` and the layout file its `layout:` line names.

use std::fs;
use std::path::{Path, PathBuf};

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use cuprite_interchange::{Outcome, compare};
use regolith_diag::{Registry, render_json};

const CODES: [&str; 2] = ["C53603", "C53605"];

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/cuprite")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn packages() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for e in fs::read_dir(corpus().join("_fixtures/pkgs")).expect("fixture packages") {
        let p = e.expect("entry").path();
        let facets = p.join("facets.cupp");
        if facets.is_file() {
            let name = p.file_name().expect("name").to_string_lossy().into_owned();
            out.push((name, read(&facets)));
        }
    }
    out.sort();
    out
}

fn compile(text: &str, pk: &[(String, String)]) -> Compiled {
    let facets: Vec<(&str, Source<'_>)> = pk
        .iter()
        .map(|(n, t)| (n.as_str(), Source { path: n, text: t }))
        .collect();
    compile_board(
        Source {
            path: "src/board.cup",
            text,
        },
        &facets,
    )
    .unwrap_or_else(|e| panic!("the board does not compile: {e:?}"))
}

/// Compare the layout file `text` with the board of `board_text`.
fn run(board_text: &str, layout_text: &str, pk: &[(String, String)]) -> Result<Outcome, Failure> {
    let c = compile(board_text, pk);
    let layout = c
        .layout
        .expect("the board names a layout")
        .expect("the layout view builds");
    compare(&layout, layout_text)
}

fn side(dir: &Path, pk: &[(String, String)]) -> Result<Outcome, Failure> {
    let board = read(&dir.join("src/board.cup"));
    let rel = board
        .split("kicad_pcb(\"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .expect("a layout line");
    run(&board, &read(&dir.join(rel)), pk)
}

fn check_refuse(case: &toml::Table, got: Result<Outcome, Failure>) -> Result<(), String> {
    let entry = case["refuse"][0].as_table().expect("refuse entry");
    let want = case["code"].as_str().expect("code");
    let ds = match got {
        Ok(_) => return Err("compared clean".to_owned()),
        Err(Failure::NotBuilt { what, .. }) => return Err(format!("not built: {what}")),
        Err(Failure::User(ds)) => ds,
    };
    let [d] = ds.as_slice() else {
        return Err(format!("{} diagnostics", ds.len()));
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    if j["code"] != want {
        return Err(format!("code {}: {}", j["code"], j["message"]));
    }
    let at = entry["at"].as_str().expect("at");
    let got_at = format!(
        "{}:{}:{}",
        j["span"]["file"].as_str().unwrap_or(""),
        j["span"]["line"],
        j["span"]["col"]
    );
    if got_at != at {
        return Err(format!("at {got_at}"));
    }
    let message = j["message"].as_str().unwrap_or_default();
    let lacks = entry["message_contains"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .find(|m| !message.contains(*m));
    match lacks {
        Some(m) => Err(format!("message lacks {m:?}: {message}")),
        None => Ok(()),
    }
}

fn cases() -> Vec<(String, PathBuf, toml::Table)> {
    let mut out = Vec::new();
    let mut dirs: Vec<PathBuf> = fs::read_dir(corpus())
        .expect("corpus")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    dirs.sort();
    for dir in dirs {
        let Ok(text) = fs::read_to_string(dir.join("expect.toml")) else {
            continue;
        };
        let case: toml::Table = text.parse().expect("expect.toml parses");
        let code = case["code"].as_str().unwrap_or_default();
        if CODES.contains(&code) {
            let name = dir
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((name, dir, case));
        }
    }
    out
}

#[test]
fn every_layout_case_refuses_its_seeded_file_and_accepts_the_clean_one() {
    let pk = packages();
    let mut bad = Vec::new();
    let all = cases();
    assert!(all.len() >= 5, "{} layout cases", all.len());
    for (name, dir, case) in all {
        if case
            .get("status")
            .is_some_and(|s| s.as_str() == Some("stub"))
        {
            bad.push(format!("{name}: still a stub"));
            continue;
        }
        if let Err(m) = check_refuse(&case, side(&dir.join("refuse"), &pk)) {
            bad.push(format!("{name}: refuse: {m}"));
        }
        match side(&dir.join("accept"), &pk) {
            Ok(_) => {}
            Err(f) => bad.push(format!("{name}: accept: {f:?}")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn blink() -> String {
    read(&corpus().join("C53603_layout_netlist_mismatch/accept/src/board.cup"))
}

fn fixture(version: &str, file: &str) -> String {
    read(&corpus().join("_fixtures/kicad").join(version).join(file))
}

fn what(f: Failure) -> String {
    let Failure::User(ds) = f else {
        panic!("not a user diagnostic: {f:?}");
    };
    let j = render_json(&ds[0], Registry::builtin()).expect("registered");
    format!(
        "{} {}",
        j["code"].as_str().unwrap_or(""),
        j["message"].as_str().unwrap_or("")
    )
}

#[test]
fn the_three_covered_file_versions_each_compare_clean_and_refuse_a_swap() {
    let pk = packages();
    for v in ["8.0", "9.0", "10.0"] {
        let out = run(&blink(), &fixture(v, "blink.kicad_pcb"), &pk)
            .unwrap_or_else(|e| panic!("{v}: {e:?}"));
        assert!(out.listed.is_empty(), "{v}: {:?}", out.listed);
        assert!(!out.not_compared.is_empty());
        let m = what(run(&blink(), &fixture(v, "blink_led_reversed.kicad_pcb"), &pk).unwrap_err());
        assert!(m.starts_with("C53603 "), "{v}: {m}");
        assert!(
            m.contains("led_a") && m.contains("d1.1") && m.contains("d1.2"),
            "{v}: {m}"
        );
    }
}

#[test]
fn a_version_outside_the_table_is_never_read_on_a_guess() {
    let pk = packages();
    let m = what(
        run(
            &blink(),
            &fixture("unsupported", "blink_v20261031.kicad_pcb"),
            &pk,
        )
        .unwrap_err(),
    );
    assert!(m.starts_with("C53605 "), "{m}");
    assert!(m.contains("20261031") && m.contains("20260206"), "{m}");
}

#[test]
fn a_file_that_is_not_a_kicad_pcb_is_named_not_guessed() {
    let pk = packages();
    for text in [
        "(kicad_sch (version 20260206))",
        "(kicad_pcb (version 20260206)",
        "plain",
    ] {
        let e = run(&blink(), text, &pk).unwrap_err();
        assert!(matches!(e, Failure::NotBuilt { .. }), "{text}: {e:?}");
    }
}
