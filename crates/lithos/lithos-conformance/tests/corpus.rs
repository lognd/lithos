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

/// The cases of the numerics of `fn` bodies (D16..D23, ~GYY9DQ9) that carry a workspace: each is
/// run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
const D16_D23_FULL: [&str; 12] = [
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
];

/// The D16..D23 case that stays a stub: `std.control.pid` does not yet check the width of its
/// error argument (lithos 4.12, D23), so `qz check` accepts the refusing line.
const D16_D23_STUB: [&str; 1] = ["lithos/R25001_narrowing_without_mode__pid_error_too_wide"];

#[test]
fn the_d16_d23_full_cases_carry_both_sources() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    for name in D16_D23_FULL {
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
            !expect.contains("status = \"stub\""),
            "{name} is still a stub"
        );
        for side in ["refuse", "accept"] {
            let src = std::fs::read_to_string(dir.join(side).join("src/main.qz"))
                .unwrap_or_else(|e| panic!("{name}: {side} source: {e}"));
            assert!(src.is_ascii(), "{name}: {side} source is not ASCII");
            assert!(
                src.trim_start().starts_with("fn ") || src.trim_start().starts_with("const "),
                "{name}: the {side} source is not an item"
            );
        }
    }
}

#[test]
fn the_d16_d23_stub_case_is_present_and_parses() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    for name in D16_D23_STUB {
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
        assert!(
            card.contains("std.control.pid(2 * (rf.id - i.d)"),
            "{name}: the card names the refusing line"
        );
        assert!(
            !dir.join("refuse").exists(),
            "{name}: a stub has no workspace"
        );
    }
}

/// The cases of the galena rulings D30..D36 (GA-59..GA-65, ~ZDBBA96): the full ones carry a
/// workspace, the stubs a card with sketched sources only.
const D30_FULL: [&str; 9] = [
    "galena/G40301_comb_cycle__out_port_self",
    "galena/G70301_safe_off_unproved__kill_not_trip",
    "galena/G70301_safe_off_unproved__beat_source",
    "galena/G90101_target_cannot_honor__block_param",
    "galena/G30102_reset_domain_crossing__no_reset_entry",
    "galena/G20502_elab_arg_missing__stages",
    "galena/G70301_safe_off_unproved__off_check_refuted",
    "galena/G90101_target_cannot_honor__clock_source",
    "galena/G90101_target_cannot_honor__pll_ref_set",
];

const D30_STUB: [&str; 2] = [
    "galena/G30102_reset_domain_crossing__other_domain",
    "galena/G90101_target_cannot_honor__t_co_skew",
];

/// The seven `G70301 safe_off_unproved` cases with a cause word (D33), by directory.
const G70301_CAUSES: [(&str, &str); 7] = [
    ("G70301_safe_off_unproved", "enable_field_missing"),
    (
        "G70301_safe_off_unproved__off_level_literal",
        "off_level_literal",
    ),
    (
        "G70301_safe_off_unproved__idle_level_literal",
        "idle_level_literal",
    ),
    (
        "G70301_safe_off_unproved__enable_not_reset_on_trip",
        "enable_not_reset_on_trip",
    ),
    (
        "G70301_safe_off_unproved__heartbeat_ports",
        "heartbeat_ports",
    ),
    ("G70301_safe_off_unproved__kill_not_trip", "kill_not_trip"),
    (
        "G70301_safe_off_unproved__off_check_refuted",
        "off_check_refuted",
    ),
];

#[test]
fn the_d30_d36_cases_are_present_and_lint() {
    let cases = find_cases(&root()).expect("the conformance tree is readable");
    for (names, stub) in [(&D30_FULL[..], false), (&D30_STUB[..], true)] {
        for name in names {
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
            assert_eq!(
                expect.contains("status = \"stub\""),
                stub,
                "{name}: stub or full"
            );
            for side in ["refuse", "accept"] {
                let main = dir.join(side).join("src/main.gln");
                assert_eq!(main.exists(), !stub, "{name}: {side} source");
                if let Ok(src) = std::fs::read_to_string(&main) {
                    assert!(src.is_ascii(), "{name}: {side} source is not ASCII");
                }
            }
        }
    }
}

#[test]
fn the_g70301_cases_carry_their_cause_word() {
    for (dir, cause) in G70301_CAUSES {
        let expect = std::fs::read_to_string(root().join("galena").join(dir).join("expect.toml"))
            .expect("expect.toml");
        assert!(
            expect.contains(&format!("witness = {{ cause = \"{cause}\" }}")),
            "{dir}: witness field cause = {cause}"
        );
        assert!(
            expect.contains(&format!("\"{cause}\"")),
            "{dir}: message_contains holds {cause}"
        );
    }
    assert!(
        !root()
            .join("galena/G70301_safe_off_unproved__two_heartbeat_ports")
            .exists(),
        "the case was renamed __heartbeat_ports (GA-62)"
    );
}

#[test]
fn the_a108_second_site_is_the_port_in_the_header() {
    let expect =
        std::fs::read_to_string(root().join("galena/G40302_comb_path_unassigned/expect.toml"))
            .expect("expect.toml");
    assert!(expect.contains("src/main.gln:1:20"), "GA-60: the port span");
    assert!(
        !expect.contains("src/main.gln:1:77"),
        "GA-60: not the assignment"
    );
}
