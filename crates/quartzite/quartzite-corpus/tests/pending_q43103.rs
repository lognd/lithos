//! The pending case of `Q43103 typestate_exit_state_mismatch`: no stage 4 check emits the code yet,
//! so the case sits under `_pending/` (skipped by the runner) and these tests keep it well formed:
//! the stated position falls on the `try` of the refusing source, and the accept source differs
//! from it by the restoring `errdefer` only.

use std::fs;
use std::path::PathBuf;

const CASE: &str = "conformance/quartzite/_pending/Q43103_typestate_exit_state_mismatch";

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
    assert_eq!(s["code"].as_str(), Some("Q43103"));
    assert_eq!(s["slug"].as_str(), Some("typestate_exit_state_mismatch"));
    assert_eq!(s["stage"].as_integer(), Some(4));
    let at = s["refuse"][0]["at"].as_str().expect("refuse at");
    assert_eq!(at, "src/main.qz:3:5");
}

#[test]
fn the_refuse_position_is_the_try_of_the_refusing_source() {
    let src = text("refuse/src/main.qz");
    let line = src.lines().nth(2).expect("line 3");
    assert!(line[4..].starts_with("try erase(f);"), "got {line:?}");
}

#[test]
fn the_accept_source_adds_only_the_restoring_errdefer() {
    let refuse = text("refuse/src/main.qz");
    let accept = text("accept/src/main.qz");
    let kept: Vec<&str> = accept
        .lines()
        .filter(|l| !l.trim_start().starts_with("errdefer lock(f);"))
        .collect();
    assert_eq!(kept, refuse.lines().collect::<Vec<_>>());
    assert!(accept.contains("    errdefer lock(f);"));
}
