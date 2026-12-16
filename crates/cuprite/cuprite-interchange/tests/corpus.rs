//! The layout cases of the cuprite corpus (C53603, C53604, C53605) run through `compile_board` and
//! `compare`: a refuse side must raise exactly the case's code at its `at` with every
//! `message_contains` entry in the message; the accept side must compare clean.
//! A side is `src/board.cup` and the layout file its `layout:` line names.

use std::fs;
use std::path::{Path, PathBuf};

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use cuprite_interchange::{Outcome, compare};
use regolith_diag::{Registry, render_json};

const CODES: [&str; 3] = ["C53603", "C53604", "C53605"];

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
    assert!(all.len() >= 6, "{} layout cases", all.len());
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

fn mech_board() -> String {
    read(&corpus().join("C53604_mech_layout_mismatch/accept/src/board.cup"))
}

/// The 10.0 blink layout with its one `Edge.Cuts` line replaced by `graphics`.
fn edge(graphics: &str) -> String {
    let pcb = fixture("10.0", "blink.kicad_pcb");
    let at = pcb
        .find("\t(gr_rect")
        .expect("the fixture's Edge.Cuts line");
    let end = at + pcb[at..].find('\n').expect("line end");
    format!("{}{}{}", &pcb[..at], graphics, &pcb[end..])
}

fn line(a: &str, b: &str) -> String {
    format!("(gr_line (start {a}) (end {b}) (layer \"Edge.Cuts\"))")
}

fn mismatch(layout: &str) -> String {
    let m = what(run(&mech_board(), layout, &packages()).unwrap_err());
    assert!(m.starts_with("C53604 "), "{m}");
    m
}

#[test]
fn the_outline_tolerance_is_five_hundredths_of_a_millimetre() {
    let pk = packages();
    for (end, ok) in [("120.04", true), ("119.96", true), ("120.06", false)] {
        let pcb = edge(&format!(
            "(gr_rect (start 100 100) (end {end} 110) (layer \"Edge.Cuts\"))"
        ));
        let got = run(&mech_board(), &pcb, &pk);
        assert_eq!(got.is_ok(), ok, "{end}: {got:?}");
    }
    let m = mismatch(&edge(
        "(gr_rect (start 100 100) (end 120 110.5) (layer \"Edge.Cuts\"))",
    ));
    assert!(
        m.contains("20mm x 10mm") && m.contains("20mm x 10.5mm"),
        "{m}"
    );
}

#[test]
fn lines_and_circles_are_read_and_an_arc_is_named_not_guessed() {
    let pk = packages();
    let square = [
        line("100 100", "120 100"),
        line("120 100", "120 110"),
        line("120 110", "100 110"),
        line("100 110", "100 100"),
        "(gr_rect (start 0 0) (end 500 500) (layer \"F.SilkS\"))".to_owned(),
    ]
    .join("\n\t");
    assert!(run(&mech_board(), &edge(&square), &pk).is_ok());
    let m = mismatch(&edge(
        "(gr_circle (center 110 105) (end 120 105) (layer \"Edge.Cuts\"))",
    ));
    assert!(m.contains("20mm x 20mm"), "{m}");
    let arc = edge("(gr_arc (start 100 100) (mid 110 95) (end 120 100) (layer \"Edge.Cuts\"))");
    let e = run(&mech_board(), &arc, &pk).unwrap_err();
    assert!(matches!(e, Failure::NotBuilt { .. }), "{e:?}");
}

#[test]
fn no_edge_cuts_is_a_mismatch_and_a_board_with_no_readable_outline_is_not_compared() {
    let pk = packages();
    let none = edge("(gr_rect (start 100 100) (end 120 110) (layer \"F.SilkS\"))");
    assert!(mismatch(&none).contains("no Edge.Cuts"));
    assert!(run(&blink(), &none, &pk).is_ok());
    let polygon = mech_board().replace("rect(20mm, 10mm)", "polygon(0mm, 0mm)");
    assert!(run(&polygon, &none, &pk).is_ok());
}

#[test]
fn a_wrong_expectation_fails_the_refuse_side() {
    let pk = packages();
    let dir = corpus().join("C53604_mech_layout_mismatch/refuse");
    for (at, token, lacks) in [("1:1", "30mm", "30mm"), ("2:1", "25mm", "at ")] {
        let case: toml::Table = format!(
            "code = \"C53604\"\n[[refuse]]\nat = \"src/board.cup:{at}\"\nmessage_contains = [\"mech.outline\", \"{token}\"]"
        )
        .parse()
        .expect("toml");
        let e = check_refuse(&case, side(&dir, &pk)).unwrap_err();
        assert!(e.contains(lacks), "{e}");
    }
}

fn hole_dir() -> PathBuf {
    corpus().join("C53604_mech_layout_mismatch__mounting_hole/accept")
}

fn hole_board() -> String {
    read(&hole_dir().join("src/board.cup"))
}

/// The mounting-hole layout with the footprint of `mh1` at KiCad `(x y)`.
fn hole_at(at: &str) -> String {
    let pcb = read(&hole_dir().join("layout/blink.kicad_pcb"));
    assert!(
        pcb.contains("(at 105 95)"),
        "the accept layout places mh1 at 105 95"
    );
    pcb.replace("(at 105 95)", &format!("(at {at})"))
}

fn diagnostics(f: Failure) -> Vec<String> {
    let Failure::User(ds) = f else {
        panic!("not a user diagnostic: {f:?}");
    };
    ds.iter()
        .map(|d| {
            let j = render_json(d, Registry::builtin()).expect("registered");
            format!(
                "{} {}",
                j["code"].as_str().unwrap_or(""),
                j["message"].as_str().unwrap_or("")
            )
        })
        .collect()
}

#[test]
fn a_mounting_hole_is_read_through_the_origin_with_y_against_kicad_y() {
    let pk = packages();
    for (at, ok) in [
        ("105 95", true),
        ("105.04 95", true),
        ("104.96 95.04", true),
        ("105.06 95", false),
        ("105 94.94", false),
        ("105 105", false),
    ] {
        let got = run(&hole_board(), &hole_at(at), &pk);
        assert_eq!(got.is_ok(), ok, "{at}: {got:?}");
    }
    let m = diagnostics(run(&hole_board(), &hole_at("105 105"), &pk).unwrap_err());
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(
        m[0].starts_with("C53604 ") && m[0].contains("[5mm, -5mm]"),
        "{m:?}"
    );
}

#[test]
fn every_wrong_mounting_hole_is_one_diagnostic_and_a_second_hole_is_compared() {
    let pk = packages();
    let two = hole_board()
        .replace(
            "part mh1: lib.generic.mounting_hole_m3;",
            "part mh1: lib.generic.mounting_hole_m3;\n    part mh2: lib.generic.mounting_hole_m3;",
        )
        .replace(
            "d: 3.2mm, plated: true } }",
            "d: 3.2mm, plated: true }, mh2: { pos: [15mm, 5mm] source \"case fixture\", d: 3.2mm, plated: true } }",
        );
    let second = |x: &str| {
        let pcb = hole_at("105 95");
        let at = pcb
            .find("\t(footprint \"fixture:MountingHole")
            .expect("hole footprint");
        let end = at + pcb[at..].find("\n\t)\n").expect("end") + 4;
        let one = &pcb[at..end];
        let two = one
            .replace("(at 105 95)", &format!("(at {x} 95)"))
            .replace("\"H1\"", "\"H2\"")
            .replace("\"mh1\"", "\"mh2\"");
        format!("{}{}{}", &pcb[..end], two, &pcb[end..])
    };
    assert!(run(&two, &second("115"), &pk).is_ok());
    let m = diagnostics(run(&two, &second("116"), &pk).unwrap_err());
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(
        m[0].contains("mech.mounting_holes.mh2") && m[0].contains("[16mm, 5mm]"),
        "{m:?}"
    );
    let both = two.replace("[5mm, 5mm]", "[6mm, 5mm]");
    let m = diagnostics(run(&both, &second("116"), &pk).unwrap_err());
    assert_eq!(m.len(), 2, "{m:?}");
}

#[test]
fn without_an_origin_the_positions_are_not_compared_and_the_report_says_so() {
    let pk = packages();
    let no_origin = hole_board().replace(", origin: [100mm, 100mm]", "");
    assert!(!no_origin.contains("origin"));
    let out = run(&no_origin, &hole_at("1 1"), &pk).expect("not compared");
    assert!(
        out.not_compared.iter().any(|n| n.contains("origin")),
        "{:?}",
        out.not_compared
    );
    let with = run(&hole_board(), &hole_at("105 95"), &pk).expect("clean");
    assert!(
        !with
            .not_compared
            .iter()
            .any(|n| n.contains("mounting holes")),
        "{:?}",
        with.not_compared
    );
}

#[test]
fn a_hole_name_that_is_a_part_of_another_class_is_no_part() {
    let pk = packages();
    let bad = hole_board().replace("mh1: { pos", "r1: { pos");
    let m = diagnostics(run(&bad, &hole_at("105 95"), &pk).unwrap_err());
    assert!(
        m[0].contains("mech.mounting_holes.r1") && m[0].contains("no_part"),
        "{m:?}"
    );
}

#[test]
fn an_unreadable_mounting_hole_pos_is_named_not_guessed() {
    let pk = packages();
    let bad = hole_board().replace("pos: [5mm, 5mm]", "pos: [5mm, 5mm, 0mm]");
    let e = run(&bad, &hole_at("105 95"), &pk).unwrap_err();
    assert!(matches!(e, Failure::NotBuilt { .. }), "{e:?}");
}
