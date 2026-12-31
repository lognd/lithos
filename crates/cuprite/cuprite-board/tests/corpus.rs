//! The cuprite conformance corpus run through `compile_board` (lithos 11.11 refuse and accept
//! runs, without the `lithos` binary: it runs no verb yet).
//!
//! A case is `refuse/src/*.cup` and `accept/src/*.cup`. The refuse side must raise exactly the
//! case's code at its `at`, with every `message_contains` entry in the rendered message; the
//! accept side must compile. Cases of codes this compiler does not check yet are counted, not
//! run. `witness` fields are not compared here: the diagnostic type keeps them with its message
//! arguments, and only the `lithos` runner reads them.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use cuprite_board::compile_board;
use cuprite_front::{Failure, Source, read_facets};
use regolith_diag::{Registry, render_json};

/// The codes `compile_board` raises today, with `R20201 name_unresolved` as the secondary of
/// the stage-2 name check. Every full case of these codes must pass.
const CHECKED: [&str; 32] = [
    "C50101", "C50102", "C50103", "C50301", "C50302", "C50401", "C50402", "C51001", "C51002",
    "C51003", "C51201", "C51301", "C51401", "C52201", "C52601", "C53108", "C53110", "C53113",
    "C53114", "C53117", "C53118", "C53119", "C53120", "C53126", "C53131", "C53135", "C53137",
    "C53141", "C53146", "C53816", "C53817", "R20201",
];

/// Cases of a checked code that are not run, with the reason: E3 on a rail or a ground, and the
/// carried port set of E1, need the carry of an `fpga_if` interface, which `lithos check` reads and
/// `cup check` does not (decision N14-L900). E4 counts the
/// port source roles, `power_out` pins and diode cathodes whose anodes are on rails (decisions
/// N14-C166, N14-C171, N14-C172, N14-C177).
///
/// E1 (decision N14-L505): the internal node case is the board of C50103
/// `internal_node_split`, which refuses it under that code.
///
/// Release 5 (N14-M254 to N14-M256): these wait for the expansion of modules (R5-4), the reader
/// of `nc` (R5-2) and two rules on nets (R5-9). Each ticket takes its own out.
const NOT_RUN: [&str; 16] = [
    "C50302_pull_path_count__one_pin",
    "C51002_bus_rise_time_slow__two_pieces_of_copper",
    "C50101_unconnected_pin__module_inner_side",
    "C50101_unconnected_pin__module_optional_role",
    "C50101_unconnected_pin__module_optional_role_outside",
    "C50101_unconnected_pin__net_of_open_roles",
    "C50101_unconnected_pin__part_in_module",
    "C50101_unconnected_pin__safe_gate_behind_nc",
    "C50401_rail_source__fed_by_an_instance_too",
    "C50401_rail_source__nothing_behind_a_port",
    "C50402_power_in_unrailed__in_module",
    "C50402_power_in_unrailed__supply_port_left_open",
    "C50301_driver_contention__fpga_ball_on_rail",
    "C50301_driver_contention__fpga_input_on_ground",
    "C50101_unconnected_pin__fpga_port_unbound",
    "C50101_unconnected_pin__internal_node",
];

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/cuprite")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every package of the shared fixtures, as `(name, text)`.
fn packages() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let dir = corpus().join("_fixtures/pkgs");
    for e in fs::read_dir(&dir).expect("fixture packages") {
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

/// The one `.cup` of a side, relative path and text.
fn board(side: &Path) -> Option<(String, String)> {
    let src = side.join("src");
    let mut files: Vec<PathBuf> = fs::read_dir(&src)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "cup"))
        .collect();
    files.sort();
    let [only] = files.as_slice() else {
        return None;
    };
    let name = only.file_name()?.to_string_lossy().into_owned();
    Some((format!("src/{name}"), read(only)))
}

/// The generated head of the cards preamble: one `use` line per bare facet name the source
/// writes and does not bind itself. Returns the head and its line count.
fn head(text: &str, pk: &[(String, String)]) -> (String, u64) {
    let words: BTreeSet<&str> = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    let bound: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("use "))
        .collect();
    let mut out = String::new();
    let mut n = 0;
    for (pkg, facets) in pk {
        let src = Source {
            path: pkg,
            text: facets,
        };
        for f in read_facets(src).expect("fixture facets read") {
            let alias = if f.name == "stm32g474ceu6" {
                "stm32g4"
            } else {
                f.name.as_str()
            };
            if words.contains(alias) && !bound.iter().any(|l| l.contains(alias)) {
                let name = &f.name;
                let as_ = if alias == name {
                    String::new()
                } else {
                    format!(" as {alias}")
                };
                writeln!(out, "use {pkg}.{name}{as_};").expect("write to a String");
                n += 1;
            }
        }
    }
    (out, n)
}

/// Compile one source behind its generated head; the line count of the head comes back so a
/// diagnostic's line can be read from the first line of the printed source.
fn compile(rel: &str, text: &str, pk: &[(String, String)]) -> (Result<(), Failure>, u64) {
    let (head, lines) = head(text, pk);
    let text = format!("{head}{text}");
    (compile_text(rel, &text, pk), lines)
}

fn compile_text(rel: &str, text: &str, pk: &[(String, String)]) -> Result<(), Failure> {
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
    compile_board(Source { path: rel, text }, &facets).map(|_| ())
}

fn parse_at(at: &str) -> (String, u64, u64) {
    let mut it = at.rsplitn(3, ':');
    let col = it.next().and_then(|c| c.parse().ok()).expect("col");
    let line = it.next().and_then(|c| c.parse().ok()).expect("line");
    (it.next().expect("path").to_owned(), line, col)
}

/// What one side of one case came to.
enum Side {
    Pass,
    NotBuilt(String),
    Fail(String),
}

fn refuse_side(case: &toml::Table, text: &str, rel: &str, pk: &[(String, String)]) -> Side {
    let entry = case["refuse"][0].as_table().expect("first refuse entry");
    let want = case["code"].as_str().expect("code");
    let (_, line, col) = parse_at(entry["at"].as_str().expect("at"));
    let (out, lines) = compile(rel, text, pk);
    let ds = match out {
        Ok(()) => return Side::Fail("compiled".to_owned()),
        Err(Failure::NotBuilt {
            what, line, col, ..
        }) => return Side::NotBuilt(format!("{what} at {line}:{col}")),
        Err(Failure::User(ds)) => ds,
    };
    let reg = Registry::builtin();
    let json: Vec<serde_json::Value> = ds
        .iter()
        .map(|d| render_json(d, reg).expect("registered"))
        .collect();
    let [one] = json.as_slice() else {
        return Side::Fail(format!("{} diagnostics", json.len()));
    };
    let got = one["code"].as_str().unwrap_or_default();
    if got != want {
        return Side::Fail(format!("code {got}: {}", one["message"]));
    }
    let span = &one["span"];
    if span["line"].as_u64() != Some(line + lines) || span["col"] != col {
        return Side::Fail(format!("at {}:{}", span["line"], span["col"]));
    }
    let message = one["message"].as_str().unwrap_or_default();
    let missing: Vec<&str> = entry["message_contains"]
        .as_array()
        .map(|a| a.iter().filter_map(toml::Value::as_str).collect())
        .unwrap_or_default();
    match missing.iter().find(|m| !message.contains(**m)) {
        Some(m) => Side::Fail(format!("message lacks {m:?}: {message}")),
        None => Side::Pass,
    }
}

fn accept_side(text: &str, rel: &str, pk: &[(String, String)]) -> Side {
    match compile(rel, text, pk).0 {
        Ok(()) => Side::Pass,
        Err(Failure::NotBuilt {
            what, line, col, ..
        }) => Side::NotBuilt(format!("{what} at {line}:{col}")),
        Err(Failure::User(ds)) => Side::Fail(format!(
            "refused: {}",
            ds.iter()
                .map(|d| render_json(d, Registry::builtin()).map_or_else(
                    |_| String::new(),
                    |j| format!("{} {}", j["code"], j["message"])
                ))
                .collect::<Vec<_>>()
                .join(" ")
        )),
    }
}

/// One line per side of every full case of a checked code, `case: side: verdict`.
fn run() -> (Vec<String>, Vec<String>) {
    let pk = packages();
    let mut bad = Vec::new();
    let mut seen = Vec::new();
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
        if case
            .get("status")
            .is_some_and(|s| s.as_str() == Some("stub"))
            || !CHECKED.contains(&code)
        {
            continue;
        }
        let name = dir
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        if NOT_RUN.contains(&name.as_str()) {
            continue;
        }
        let (Some((rr, rt)), Some((ar, at))) =
            (board(&dir.join("refuse")), board(&dir.join("accept")))
        else {
            bad.push(format!("{name}: a side is not one .cup file"));
            continue;
        };
        seen.push(name.clone());
        for (label, side) in [
            ("refuse", refuse_side(&case, &rt, &rr, &pk)),
            ("accept", accept_side(&at, &ar, &pk)),
        ] {
            match side {
                Side::Pass => {}
                Side::NotBuilt(w) => bad.push(format!("{name}: {label}: not built: {w}")),
                Side::Fail(m) => bad.push(format!("{name}: {label}: {m}")),
            }
        }
    }
    (seen, bad)
}

#[test]
fn every_case_of_a_checked_code_passes_both_runs() {
    let (seen, bad) = run();
    assert!(seen.len() >= 39, "{seen:?}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The refuse side of each case the Release 5 reader owns raises the code of the case, at the
/// place its `expect.toml` names.
#[test]
fn refuse_sides_of_release_5_reader() {
    let pk = packages();
    for name in [
        "C53137_board_only_entry_in_module",
        "C53137_board_only_entry_in_module__chassis",
        "C53137_board_only_entry_in_module__todo",
        "C53141_suffix_on_port_role",
        "C53135_reach_into_block__port_on_a_connector",
        "C53117_boot_incomplete__given_twice",
        "R20201_name_unresolved__axis_of_the_board",
        "R20201_name_unresolved__name_of_the_board_in_a_module",
        "C53146_pin_in_two_nets__nc",
    ] {
        let dir = corpus().join(name);
        let case: toml::Table = read(&dir.join("expect.toml")).parse().expect("expect.toml");
        let (rel, text) = board(&dir.join("refuse")).expect("refuse source");
        assert!(
            matches!(refuse_side(&case, &text, &rel, &pk), Side::Pass),
            "{name}"
        );
        assert!(!NOT_RUN.contains(&name), "{name} is run");
    }
}

/// The check is not vacuous: a wrong `at` or a message the diagnostic does not carry fails the
/// refuse side of a C53816 case.
#[test]
fn a_wrong_expectation_fails_the_refuse_side() {
    let pk = packages();
    let dir = corpus().join("C53816_one_shot_unsafe");
    let (rel, text) = board(&dir.join("refuse")).expect("refuse source");
    let right = read(&dir.join("expect.toml"));
    let verdict = |toml_text: &str| {
        let case: toml::Table = toml_text.parse().expect("parses");
        refuse_side(&case, &text, &rel, &pk)
    };
    assert!(matches!(verdict(&right), Side::Pass));
    let moved = right.replace("src/board.cup:16:3", "src/board.cup:16:4");
    assert!(matches!(verdict(&moved), Side::Fail(_)));
    let other = right.replace("\"d_fire.o\"", "\"d_arm.o\"");
    assert!(matches!(verdict(&other), Side::Fail(_)));
}

/// The first `<name>` placeholder left in a rendered message, if any.
fn unfilled(message: &str) -> Option<&str> {
    let mut rest = message;
    while let Some(i) = rest.find('<') {
        let tail = &rest[i + 1..];
        let n = tail
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        if n > 0 && tail[n..].starts_with('>') {
            return Some(&rest[i..i + n + 2]);
        }
        rest = tail;
    }
    None
}

/// No code the cuprite corpus can make the compiler raise renders a message with an unfilled
/// `<placeholder>`: a meaning cell that names more arguments than its emitter fills needs its
/// own `template:` clause.
#[test]
fn no_rendered_message_has_an_unfilled_placeholder() {
    let pk = packages();
    let reg = Registry::builtin();
    let mut bad = Vec::new();
    let mut codes = BTreeSet::new();
    let mut dirs: Vec<PathBuf> = fs::read_dir(corpus())
        .expect("corpus")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    dirs.sort();
    for dir in dirs {
        let name = dir
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        if NOT_RUN.contains(&name.as_str()) {
            continue;
        }
        let Some((rel, text)) = board(&dir.join("refuse")) else {
            continue;
        };
        let (out, _) = compile(&rel, &text, &pk);
        let Err(Failure::User(ds)) = out else {
            continue;
        };
        for d in &ds {
            let j = render_json(d, reg).expect("registered");
            let code = j["code"].as_str().unwrap_or_default().to_owned();
            let message = j["message"].as_str().unwrap_or_default();
            if let Some(p) = unfilled(&format!("{message} {}", j["fixit"])) {
                bad.push(format!("{name}: {code}: {p} in {message}"));
            }
            codes.insert(code);
        }
    }
    assert!(codes.len() >= 19, "{codes:?}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_placeholder_scan_finds_a_name_and_ignores_a_comparison() {
    assert_eq!(unfilled("rail `<rail>` is bad"), Some("<rail>"));
    assert_eq!(unfilled("a < b and c > d"), None);
    assert_eq!(unfilled("x <= 3"), None);
}

/// The refuse side of each case the five rules of a wire own raises the code of the case, at the
/// place its `expect.toml` names.
#[test]
fn refuse_sides_of_release_5_wires() {
    let pk = packages();
    for name in [
        "C53133_nets_joined_by_block",
        "C53133_nets_joined_by_block__in_a_module",
        "C53136_net_kind_conflict",
        "C53136_net_kind_conflict__switched_ground",
        "C53136_net_kind_conflict__two_levels_apart",
        "C53138_net_type_missing",
        "C53138_net_type_missing__gate_left_open",
        "C53138_net_type_missing__nothing_outside",
        "C53139_board_only_clause_in_module",
        "C53140_net_clauses_differ",
        "C50201_undriven_input__ground_against_safe",
        "C50401_rail_source__nothing_behind_a_port",
        "C50401_rail_source__fed_by_an_instance_too",
        "C50101_unconnected_pin__module_inner_side",
        "C50101_unconnected_pin__module_optional_role",
        "C50101_unconnected_pin__module_optional_role_outside",
        "C50101_unconnected_pin__module_signal_role",
        "C50101_unconnected_pin__net_of_open_roles",
    ] {
        let dir = corpus().join(name);
        let case: toml::Table = read(&dir.join("expect.toml")).parse().expect("expect.toml");
        let (rel, text) = board(&dir.join("refuse")).expect("refuse source");
        assert!(
            matches!(refuse_side(&case, &text, &rel, &pk), Side::Pass),
            "{name}"
        );
        assert!(!NOT_RUN.contains(&name), "{name} is run");
    }
}
