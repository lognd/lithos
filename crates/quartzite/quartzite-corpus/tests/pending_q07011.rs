//! The pending case of `Q07011 fact_bool_spelling`. The front end emits the code (the fact reader,
//! `quartzite-front` tests/facts.rs), but the case runner has no slot to hand a case its own fact
//! file, so the case sits under `_pending/` (skipped by the runner) and these tests keep it well
//! formed: the stated position falls on the `no` of the refusing fact file, and the accept file
//! differs from it by the spelling of that one value.

use std::fs;
use std::path::PathBuf;

const CASE: &str = "conformance/quartzite/_pending/Q07011_fact_bool_spelling";
const FACTS: &str = "pkgs/lib.st/stm32g474.qzf";

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(CASE)
        .join(rel)
}

fn text(rel: &str) -> String {
    fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn stanza() -> toml::Table {
    text("expect.toml").parse().expect("expect.toml parses")
}

#[test]
fn the_pending_case_names_the_code_and_the_refuse_position() {
    let s = stanza();
    assert_eq!(s["code"].as_str(), Some("Q07011"));
    assert_eq!(s["slug"].as_str(), Some("fact_bool_spelling"));
    assert_eq!(s["stage"].as_integer(), Some(0));
    let at = s["refuse"][0]["at"].as_str().expect("refuse at");
    assert_eq!(at, format!("{FACTS}:2:62"));
}

#[test]
fn the_refuse_position_is_the_no_of_the_boolean_fact() {
    let src = text(&format!("refuse/{FACTS}"));
    let line = src.lines().nth(1).expect("line 2");
    assert!(line[61..].starts_with("no,"), "got {line:?}");
    assert!(line.starts_with("addrspace data {"), "got {line:?}");
}

#[test]
fn the_accept_file_differs_by_the_spelling_of_the_one_fact() {
    let refuse = text(&format!("refuse/{FACTS}"));
    let accept = text(&format!("accept/{FACTS}"));
    assert_eq!(refuse.replacen("exec: no", "exec: false", 1), accept);
}
