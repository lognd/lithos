//! Every conformance case stanza of the repository parses and lints (lithos 11.11), including
//! the D11..D15 stub cases (~1R78AA0).

use std::path::{Path, PathBuf};

use lithos_conformance::runner::find_cases;
use lithos_conformance::stanza::Stanza;

/// The `conformance/` directory at the repository root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance")
}

/// The D11..D15 stub cases of the handle parameters and the committed duty write.
const D11_D15: [&str; 4] = [
    "lithos/R25301_kind_mismatch__latest_other_layout",
    "quartzite/Q03301_route_none__duty_commit_other_timer",
    "quartzite/Q31105_routed_channel_read_without_stream__every_task",
    "quartzite/Q33602_commit_after_event__current_deadline_60us",
];

#[test]
fn every_case_stanza_parses_and_lints() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    assert!(!cases.is_empty(), "no case found under conformance/");
    let mut bad = Vec::new();
    for case in &cases {
        let text = std::fs::read_to_string(case.join("expect.toml")).expect("expect.toml reads");
        match Stanza::parse(&text) {
            Ok(s) => bad.extend(
                s.lint()
                    .into_iter()
                    .map(|p| format!("{}: {p}", case.display())),
            ),
            Err(e) => bad.push(format!("{}: {e}", case.display())),
        }
    }
    assert!(bad.is_empty(), "stanza problems:\n{}", bad.join("\n"));
}

#[test]
fn the_d11_d15_stub_cases_are_present() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    for name in D11_D15 {
        let dir = root().join(name);
        assert!(
            cases.iter().any(|c| c.ends_with(name) || c == &dir),
            "{name} is not a case"
        );
        let text = std::fs::read_to_string(dir.join("expect.toml")).expect("expect.toml reads");
        let s = Stanza::parse(&text).expect("parses");
        assert!(s.lint().is_empty(), "{name}: {:?}", s.lint());
        assert!(text.contains("status = \"stub\""), "{name} is a stub");
    }
}
