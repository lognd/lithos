//! Every conformance case stanza of the repository parses and lints (lithos 11.11), including
//! the D11..D15 stub cases (~1R78AA0).

use std::path::{Path, PathBuf};

use lithos_conformance::runner::{Outcome, find_cases, lint_case};

/// The `conformance/` directory at the repository root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance")
}

/// The D11..D15 stub cases of the handle parameters and the committed duty write.
const D11_D15: [&str; 3] = [
    "lithos/R25301_kind_mismatch__latest_other_layout",
    "quartzite/Q31105_routed_channel_read_without_stream__every_task",
    "quartzite/Q33602_commit_after_event__current_deadline_60us",
];

#[test]
fn every_case_stanza_parses_and_lints() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    assert!(!cases.is_empty(), "no case found under conformance/");
    let mut bad = Vec::new();
    for case in &cases {
        if let Outcome::Invalid(problems) = lint_case(case) {
            bad.extend(
                problems
                    .into_iter()
                    .map(|p| format!("{}: {p}", case.display())),
            );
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
            cases.iter().any(|c| c.ends_with(name)),
            "{name} is not a case"
        );
        assert!(
            matches!(lint_case(&dir), Outcome::Pass),
            "{name} does not lint"
        );
    }
}

/// The D16..D23 stub cases of the numerics of `fn` bodies (~GYY9DQ9): each is a stub stanza
/// whose card carries the refusing and the accepted source.
const D16_D23: [&str; 13] = [
    "quartzite/Q25304_int_runtime_slash__fixed_runtime_divisor",
    "lithos/R25009_fixed_precision_lost__inexact_constant_divisor",
    "lithos/R25301_kind_mismatch__body_sum_of_two_dimensions",
    "lithos/R25201_dimensionless_literal__body_bare_offset",
    "lithos/R25001_narrowing_without_mode__accumulate_no_range_word",
    "lithos/R25009_fixed_precision_lost__return_of_product",
    "lithos/R25001_narrowing_without_mode__constructor_field",
    "lithos/R25401_uncertainty_dropped__fn_auto_into_plain_result",
    "lithos/R25401_uncertainty_dropped__ferr_alone_is_not_a_bound",
    "quartzite/Q45302_index_may_be_out_of_range",
    "quartzite/Q25505_fixed_scales_mixed__max_operands",
    "lithos/R25001_narrowing_without_mode__sin_into_i16",
    "lithos/R25001_narrowing_without_mode__pid_error_too_wide",
];

/// The `quartzite` fences of a card, the sources of a stub case.
fn card_sources(card: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    for line in card.lines() {
        match (&mut cur, line.trim_end()) {
            (None, "```quartzite") => cur = Some(String::new()),
            (Some(_), "```") => out.extend(cur.take()),
            (Some(buf), l) => {
                buf.push_str(l);
                buf.push('\n');
            }
            _ => {}
        }
    }
    out
}

#[test]
fn the_d16_d23_stub_cases_are_present_and_parse() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    for name in D16_D23 {
        let dir = root().join(name);
        assert!(
            cases.iter().any(|c| c.ends_with(name)),
            "{name} is not a case"
        );
        assert!(
            matches!(lint_case(&dir), Outcome::Pass),
            "{name} does not lint"
        );
        let expect = std::fs::read_to_string(dir.join("expect.toml")).expect("expect.toml");
        assert!(
            expect.contains("status = \"stub\""),
            "{name} is not a stub: an implementation wave turns it into a workspace"
        );
        let card = std::fs::read_to_string(dir.join("card.md")).expect("card.md");
        let sources = card_sources(&card);
        // every case but the pid one (it runs on the esc board) shows its refusing and accepted source
        let want = if name.ends_with("pid_error_too_wide") {
            0
        } else {
            2
        };
        assert_eq!(sources.len(), want, "{name}: sources in the card");
        for src in &sources {
            assert!(
                src.trim_start().starts_with("fn ") || src.trim_start().starts_with("const "),
                "{name}: a source is not an item: {src}"
            );
            assert!(src.is_ascii(), "{name}: a source is not ASCII");
            assert_eq!(
                src.matches(['(', '<', '[', '{']).count(),
                src.matches([')', '>', ']', '}']).count() - src.matches("->").count(),
                "{name}: brackets of a source do not balance: {src}"
            );
        }
    }
}
