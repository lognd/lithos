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
const D16_D23_FULL: [&str; 15] = [
    "quartzite/Q25304_int_runtime_slash__fixed_runtime_divisor",
    "lithos/R25009_fixed_precision_lost__inexact_constant_divisor",
    "lithos/R25301_kind_mismatch__body_sum_of_two_dimensions",
    "lithos/R25201_dimensionless_literal__body_bare_offset",
    "lithos/R25001_narrowing_without_mode__accumulate_no_range_word",
    "lithos/R25009_fixed_precision_lost__return_of_product",
    "lithos/R25009_fixed_precision_lost__decimal_product_returned",
    "lithos/R25009_fixed_precision_lost__decimal_product_stored",
    "lithos/R25001_narrowing_without_mode__constructor_field",
    "lithos/R25401_uncertainty_dropped__fn_auto_into_plain_result",
    "lithos/R25401_uncertainty_dropped__ferr_alone_is_not_a_bound",
    "quartzite/Q45302_index_may_be_out_of_range",
    "quartzite/Q25505_fixed_scales_mixed__max_operands",
    "lithos/R25001_narrowing_without_mode__sin_into_i16",
    "lithos/R25001_narrowing_without_mode__pid_error_too_wide",
];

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
                ["fn ", "const ", "let "]
                    .iter()
                    .any(|h| src.trim_start().starts_with(h)),
                "{name}: the {side} source is not an item"
            );
        }
    }
}

/// The cases of the galena rulings D30..D36 (GA-59..GA-65, ~ZDBBA96): the full ones carry a
/// workspace, the stubs a card with sketched sources only.
const D30_FULL: [&str; 16] = [
    "galena/G40301_comb_cycle__out_port_self",
    "galena/G70308_kill_not_trip",
    "galena/G70310_beat_source",
    "galena/G90109_block_kit_param",
    "galena/G30112_reset_entry_count__no_reset_entry",
    "galena/G20502_elab_arg_missing__stages",
    "galena/G70301_safe_off_unproved",
    "galena/G90111_clock_source_unknown",
    "galena/G90112_pll_ref_set_unsupported",
    "galena/G30112_reset_entry_count",
    "galena/G70304_off_level_literal",
    "galena/G70305_idle_level_literal",
    "galena/G70306_enable_field_missing",
    "galena/G70307_enable_not_reset_on_trip",
    "galena/G70309_heartbeat_ports",
    "galena/G90110_part_not_in_kit",
];

const D30_STUB: [&str; 3] = [
    "galena/G30102_reset_domain_crossing",
    "galena/G90108_gate_outputs_split_banks",
    "galena/G70311_duty_cone_leaf_unchecked",
];

/// The cases split from `G70301 safe_off_unproved` (decision GA-66; D33), by directory: the
/// code, and the witness field `cause` only for the code that keeps off-proof outcome words.
const G70301_SPLIT: [(&str, &str); 8] = [
    ("G70301_safe_off_unproved", "G70301"),
    ("G70304_off_level_literal", "G70304"),
    ("G70305_idle_level_literal", "G70305"),
    ("G70306_enable_field_missing", "G70306"),
    ("G70307_enable_not_reset_on_trip", "G70307"),
    ("G70308_kill_not_trip", "G70308"),
    ("G70309_heartbeat_ports", "G70309"),
    ("G70310_beat_source", "G70310"),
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
fn the_g70301_split_cases_carry_their_code() {
    for (dir, code) in G70301_SPLIT {
        let expect = std::fs::read_to_string(root().join("galena").join(dir).join("expect.toml"))
            .expect("expect.toml");
        assert!(
            expect.contains(&format!("code = \"{code}\"")),
            "{dir}: code = {code}"
        );
        if code == "G70301" {
            assert!(
                expect.contains("witness = { cause = \"off_check_refuted\" }"),
                "{dir}: witness field cause"
            );
        } else {
            assert!(expect.contains("witness = {}"), "{dir}: no cause word");
        }
    }
    for old in [
        "G70301_safe_off_unproved__two_heartbeat_ports",
        "G70301_safe_off_unproved__beat_source",
        "G70301_safe_off_unproved__off_check_refuted",
        "G30102_reset_domain_crossing__no_reset_entry",
        "G90101_target_cannot_honor__block_param",
    ] {
        assert!(
            !root().join("galena").join(old).exists(),
            "{old} moved to its own code (GA-66)"
        );
    }
}

/// The cases of the one spelling `?U!E` (decision N14-M249, Release 4 row R4-09): the `Q25830`
/// cases wait under `_pending/` for the type grammar; no source of the register writes a nested
/// type as an accepted one.
const Q25830_PENDING: [&str; 6] = [
    "Q25830_optional_and_error_nested",
    "Q25830_optional_and_error_nested__other_order",
    "Q25830_optional_and_error_nested__inferred_set",
    "Q25830_optional_and_error_nested__parameter",
    "Q25830_optional_and_error_nested__local",
    "Q25830_optional_and_error_nested__static",
];

#[test]
fn the_q25830_cases_pair_a_nested_type_with_the_flat_one() {
    let dir = root().join("quartzite/_pending");
    for name in Q25830_PENDING {
        let read = |side: &str| {
            std::fs::read_to_string(dir.join(name).join(side).join("src/main.qz"))
                .unwrap_or_else(|e| panic!("{name}: {side} source: {e}"))
        };
        let (refuse, accept) = (read("refuse"), read("accept"));
        assert!(
            refuse.contains("(?u8)!") || refuse.contains("?(u8!"),
            "{name}: the refuse source writes no nested type"
        );
        assert!(
            accept.contains("?u8!") && !accept.contains("(?u8)!") && !accept.contains("?(u8!"),
            "{name}: the accept source is not the flat `?u8!E`"
        );
        let card = std::fs::read_to_string(dir.join(name).join("card.md")).expect("card.md");
        assert!(
            card.contains("grammar gap"),
            "{name}: the card does not name the gap"
        );
    }
}

#[test]
fn the_q25808_to_q25810_cases_follow_the_one_spelling() {
    let q = root().join("quartzite");
    let read = |p: &str| std::fs::read_to_string(q.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    // Q25808 keeps the two written none cases as its refuse source; its accept is flat
    assert!(read("Q25808_outcome_optional_ok_with_none/refuse/src/main.qz").contains("?(?u8)!"));
    assert!(!read("Q25808_outcome_optional_ok_with_none/accept/src/main.qz").contains("(?u8)!"));
    // Q25809 is a stub: no source reaches it
    let stub = read("Q25809_chain_step_none_into_optional_ok/expect.toml");
    assert!(stub.contains("status = \"stub\""));
    assert!(
        !q.join("Q25809_chain_step_none_into_optional_ok/refuse")
            .exists()
    );
    // Q25810 carries the two sources of the example of 15.5
    let refuse = read("Q25810_try_none_into_optional_ok/refuse/src/main.qz");
    assert!(refuse.contains("first<?u8>(xs)") && refuse.contains("-> ?V!auto"));
    let accept = read("Q25810_try_none_into_optional_ok/accept/src/main.qz");
    assert!(accept.contains("first<u8>(xs)"));
}

/// The cases of "what only hands on is `try`" (decision N14-M241, Release 4 row R4-01): the
/// `Q25829` cases wait under `_pending/` for the optional, outcome and `try`/`orelse` grammar.
/// Each pairs a refused hand-on with the `try` (or a legal form) that says it.
const Q25829_PENDING: [&str; 6] = [
    "Q25829_orelse_is_try",
    "Q25829_orelse_is_try__block",
    "Q25829_orelse_is_try__task",
    "Q25829_orelse_is_try__lambda",
    "Q25829_orelse_is_try__match_hands_on",
    "Q25829_orelse_is_try__match_errors",
];

#[test]
fn the_q25829_cases_pair_a_hand_on_with_try() {
    let dir = root().join("quartzite/_pending");
    for name in Q25829_PENDING {
        let read = |side: &str| {
            std::fs::read_to_string(dir.join(name).join(side).join("src/main.qz"))
                .unwrap_or_else(|e| panic!("{name}: {side} source: {e}"))
        };
        let (refuse, accept) = (read("refuse"), read("accept"));
        let match_case = name.contains("match_");
        assert!(
            if match_case {
                refuse.contains("match") && refuse.contains("=> return")
            } else {
                refuse.contains("orelse") && refuse.contains("return none")
            },
            "{name}: the refuse source hands nothing on"
        );
        assert!(
            !accept.contains("orelse return none") && !accept.contains("orelse { return none; }"),
            "{name}: the accept source still hands the none on"
        );
        assert!(
            match_case || accept.contains("try "),
            "{name}: the accept source does not say `try`"
        );
        let card = std::fs::read_to_string(dir.join(name).join("card.md")).expect("card.md");
        assert!(
            card.contains("grammar gap"),
            "{name}: the card names no gap"
        );
    }
}

/// `Q25818 absent_and_failed_joined` (decision N14-M250, rows R4-10 and R7-02): either word on a
/// `?T!E` gives one answer to two facts. The four cases stand with the full cases; the accept is a
/// three-arm `match` or a `try`.
#[test]
fn the_q25818_cases_pair_a_handler_on_a_joined_value_with_a_match() {
    let dir = root().join("quartzite");
    for name in [
        "Q25818_absent_and_failed_joined",
        "Q25818_absent_and_failed_joined__call",
        "Q25818_absent_and_failed_joined__catch",
        "Q25818_absent_and_failed_joined__within",
    ] {
        let read = |side: &str| {
            std::fs::read_to_string(dir.join(name).join(side).join("src/main.qz"))
                .unwrap_or_else(|e| panic!("{name}: {side} source: {e}"))
        };
        let (refuse, accept) = (read("refuse"), read("accept"));
        let joined = refuse.contains("-> ?u8!LookupError") || refuse.contains("within 1ms");
        assert!(
            joined && (refuse.contains("orelse 0") || refuse.contains("catch 0")),
            "{name}: the refuse source does not hand a `?T!E` to a handler"
        );
        assert!(
            !accept.contains("orelse 0")
                && !accept.contains("catch 0")
                && (accept.contains("match") || accept.contains("try ")),
            "{name}: the accept source does not take the three cases flat"
        );
        let card = std::fs::read_to_string(dir.join(name).join("card.md")).expect("card.md");
        assert!(
            !card.contains("grammar gap"),
            "{name}: the card still names a gap"
        );
    }
}

/// `Q34123 error_dropped_on_return` (decisions N14-Q176, N14-M267, row R7-03): a handler or an arm
/// that takes an error in a periodic or interrupt context and does nothing. The six cases stand
/// with the full cases; the refuse has an empty `{}` where the accept has `return`.
#[test]
fn the_q34123_cases_pair_an_empty_error_handler_with_a_return() {
    let dir = root().join("quartzite");
    for name in [
        "Q34123_error_dropped_on_return",
        "Q34123_error_dropped_on_return__arm_over_plain_error",
        "Q34123_error_dropped_on_return__error_arm",
        "Q34123_error_dropped_on_return__interrupt",
        "Q34123_error_dropped_on_return__named_arm",
        "Q34123_error_dropped_on_return__rest_arm",
    ] {
        let read = |side: &str| {
            std::fs::read_to_string(dir.join(name).join(side).join("src/main.qz"))
                .unwrap_or_else(|e| panic!("{name}: {side} source: {e}"))
        };
        let (refuse, accept) = (read("refuse"), read("accept"));
        assert!(
            refuse.contains("catch {}") || refuse.contains("=> {}"),
            "{name}: the refuse source has no empty handler or arm"
        );
        assert!(
            !accept.contains("catch {}") && accept.contains("return"),
            "{name}: the accept source does not return"
        );
        assert!(
            refuse.contains(" every ") || refuse.contains("inside interrupt"),
            "{name}: the refuse source is in no periodic or interrupt context"
        );
    }
}
