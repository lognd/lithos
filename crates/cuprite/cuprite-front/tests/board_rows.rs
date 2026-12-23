//! The `testpoint` and `assumed(..)` rows are carried as records (cuprite 7.3, 7.5 E15, E16, E20).
//! The rows stay named in `skipped`: no check reads them yet, so the netlist stays incomplete.

use cuprite_front::{Board, Failure, Source, read_board};
use regolith_diag::{Registry, render_json};

/// The lines every board declares before its parts.
const HEAD: &str = "  boundary { temp_amb: -20degC..=50degC source \"case fixture\" }\n  derating: none;\n  layout: none source \"case fixture\";\n  power_mode run;\n";

/// A board whose body (after the head) is `body`.
fn read(body: &str) -> Result<Board, Failure> {
    let text = format!("board t rev a {{\n{HEAD}{body}\n}}\n");
    let src = Source {
        path: "t.cup",
        text: &text,
    };
    read_board(src)
}

fn board(body: &str) -> Board {
    read(body).unwrap_or_else(|f| panic!("expected a board, got {f:?}"))
}

const TP: &str = "  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom, pitch: 2.54mm }\n  testpoint inj_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz, inject: [stuck_low, open] }\n";

#[test]
fn testpoint_class_is_carried() {
    let b = board(TP);
    assert_eq!(b.testpoint_rows[0].class.as_deref(), Some(".pogo"));
}

#[test]
fn testpoint_side_is_carried() {
    let b = board(TP);
    assert_eq!(b.testpoint_rows[0].side.as_deref(), Some(".bottom"));
}

#[test]
fn testpoint_bandwidth_is_carried_as_written() {
    let b = board(TP);
    assert_eq!(b.testpoint_rows[1].bandwidth.as_deref(), Some("100MHz"));
}

#[test]
fn testpoint_inject_words_are_carried() {
    let b = board(TP);
    assert_eq!(b.testpoint_rows[1].inject, ["stuck_low", "open"]);
}

#[test]
fn testpoint_without_inject_has_an_empty_list() {
    let b = board(TP);
    assert!(b.testpoint_rows[0].inject.is_empty());
}

#[test]
fn testpoint_row_names_its_net() {
    let b = board(TP);
    assert_eq!(b.testpoint_rows[0].net.as_deref(), Some("v3v3"));
}

#[test]
fn testpoint_net_still_in_testpoint_nets() {
    let b = board(TP);
    assert_eq!(
        b.testpoint_nets,
        [
            ("tp_3v3".to_owned(), "v3v3".to_owned()),
            ("inj_sda".to_owned(), "sda1".to_owned())
        ]
    );
}

#[test]
fn testpoint_names_still_listed() {
    let b = board(TP);
    assert_eq!(b.testpoints, ["tp_3v3", "inj_sda"]);
}

const NET: &str = "  net sda1: open_drain { a.1, b.2 } assumed(net_unreachable, because: \"under the package\", expires: \"2027-03-01\");\n";

#[test]
fn assumed_slug_is_carried() {
    let b = board(NET);
    assert_eq!(b.waivers[0].slug, "net_unreachable");
}

#[test]
fn assumed_because_is_carried_without_quotes() {
    let b = board(NET);
    assert_eq!(b.waivers[0].because, "under the package");
}

#[test]
fn assumed_expires_is_carried_without_quotes() {
    let b = board(NET);
    assert_eq!(b.waivers[0].expires, "2027-03-01");
}

#[test]
fn assumed_owner_is_the_net_it_trails() {
    let b = board(NET);
    assert_eq!(b.waivers[0].owner, "sda1");
}

#[test]
fn assumed_on_a_rail_names_the_rail() {
    let b = board(
        "  rail v3v3 from j1.vin { u2.vdd } assumed(net_unreachable, because: \"x\", expires: \"2027-03-01\");\n",
    );
    assert_eq!(b.waivers[0].owner, "v3v3");
}

#[test]
fn assumed_records_where_it_was_written() {
    let b = board(NET);
    assert_eq!(b.waivers[0].at.line, 6);
}

/// The registered code and the whole rendered text of a refusal of `body`.
fn refusal(body: &str) -> (String, String) {
    match read(body) {
        Err(Failure::User(d)) => {
            let j = render_json(&d[0], Registry::builtin()).expect("registered");
            let code = j["code"].as_str().unwrap_or_default().to_owned();
            (code, j.to_string())
        }
        other => panic!("expected a registered refusal, got {other:?}"),
    }
}

/// A net row whose waiver is `w`.
fn net_with(w: &str) -> String {
    format!("  net n: push_pull {{ a.1 }} {w};\n")
}

#[test]
fn assumed_missing_expires_is_syntax_unexpected_naming_the_field() {
    let (code, text) = refusal(&net_with("assumed(net_unreachable, because: \"x\")"));
    assert_eq!(code, "R10201", "{text}");
    assert!(text.contains("expires"), "{text}");
}

#[test]
fn assumed_missing_because_is_syntax_unexpected_naming_the_field() {
    let (code, text) = refusal(&net_with(
        "assumed(net_unreachable, expires: \"2027-03-01\")",
    ));
    assert_eq!(code, "R10201", "{text}");
    assert!(text.contains("because"), "{text}");
}

#[test]
fn assumed_empty_because_is_syntax_unexpected_naming_the_field() {
    let (code, text) = refusal(&net_with(
        "assumed(net_unreachable, because: \"\", expires: \"2027-03-01\")",
    ));
    assert_eq!(code, "R10201", "{text}");
    assert!(text.contains("because"), "{text}");
}

#[test]
fn assumed_expires_that_is_no_date_is_syntax_unexpected() {
    for bad in [
        "soon",
        "2027-3-1",
        "2027-02-30",
        "2027-13-01",
        "27-03-01",
        "",
    ] {
        let w = format!("assumed(net_unreachable, because: \"x\", expires: \"{bad}\")");
        let (code, text) = refusal(&net_with(&w));
        assert_eq!(code, "R10201", "{bad}: {text}");
        assert!(text.contains("expires"), "{bad}: {text}");
    }
}

#[test]
fn assumed_with_a_real_leap_day_is_read() {
    let w = "assumed(net_unreachable, because: \"x\", expires: \"2028-02-29\")";
    assert_eq!(board(&net_with(w)).waivers[0].expires, "2028-02-29");
}

#[test]
fn assumed_repeated_field_is_syntax_unexpected_naming_the_field() {
    let w = "assumed(net_unreachable, because: \"x\", because: \"y\", expires: \"2027-03-01\")";
    let (code, text) = refusal(&net_with(w));
    assert_eq!(code, "R10201", "{text}");
    assert!(text.contains("because"), "{text}");
}

#[test]
fn assumed_unknown_key_is_syntax_unexpected_naming_the_key() {
    let w = "assumed(net_unreachable, because: \"x\", expires: \"2027-03-01\", owner: \"me\")";
    let (code, text) = refusal(&net_with(w));
    assert_eq!(code, "R10201", "{text}");
    assert!(text.contains("owner"), "{text}");
}

#[test]
fn assumed_value_that_is_no_string_is_syntax_unexpected() {
    let w = "assumed(net_unreachable, because: x, expires: \"2027-03-01\")";
    let (code, text) = refusal(&net_with(w));
    assert_eq!(code, "R10201", "{text}");
    assert!(text.contains("because"), "{text}");
}

#[test]
fn assumed_unknown_slug_is_name_unresolved_with_the_nearest_name() {
    let w = "assumed(net_unreachabel, because: \"x\", expires: \"2027-03-01\")";
    let (code, text) = refusal(&net_with(w));
    assert_eq!(code, "R20201", "{text}");
    assert!(text.contains("net_unreachabel"), "{text}");
    assert!(text.contains("net_unreachable"), "{text}");
}

#[test]
fn assumed_slug_of_a_reason_word_is_read() {
    let w = "assumed(missing_evidence, because: \"x\", expires: \"2027-03-01\")";
    assert_eq!(board(&net_with(w)).waivers[0].slug, "missing_evidence");
}

const WAIVER: &str =
    "assumed(net_unreachable, because: \"under the package\", expires: \"2027-03-01\")";

#[test]
fn assumed_on_a_module_instance_is_carried_with_its_owner() {
    let b = board(&format!("  inst m1 = chan(x: 1) {WAIVER};\n"));
    let w = &b.module_insts[0].waivers;
    assert_eq!(
        (w.len(), w[0].slug.as_str(), w[0].owner.as_str()),
        (1, "net_unreachable", "m1")
    );
    assert!(
        b.waivers.is_empty(),
        "an instance waiver is not a net waiver"
    );
}

#[test]
fn assumed_follows_the_source_clause_on_an_instance() {
    let b = board(&format!(
        "  inst m1 = chan(x: 1) source \"fixture\" {WAIVER};\n"
    ));
    assert_eq!(b.module_insts[0].waivers.len(), 1);
}

#[test]
fn assumed_on_a_pattern_instance_is_carried() {
    let b = board(&format!(
        "  inst b = std.half_bridges(high: [q1], low: [q2]) {WAIVER};\n"
    ));
    assert_eq!(b.insts[0].waivers[0].owner, "b");
}

#[test]
fn assumed_on_a_bus_is_carried_after_except() {
    let b = board(&format!(
        "  bus i2c_main: I2c {{ controller: m.i2c1(..), target: s.i2c(..) }} except [scl] {WAIVER};\n"
    ));
    assert_eq!(b.buses[0].except, ["scl"]);
    assert_eq!(b.buses[0].waivers[0].owner, "i2c_main");
}

#[test]
fn assumed_on_a_bus_without_except_is_carried() {
    let b = board(&format!(
        "  bus i2c_main: I2c {{ controller: m.i2c1(..), target: s.i2c(..) }} {WAIVER};\n"
    ));
    assert_eq!(b.buses[0].waivers.len(), 1);
}

#[test]
fn a_malformed_waiver_on_an_instance_or_bus_is_syntax_unexpected() {
    let bad = "assumed(net_unreachable, because: \"x\")";
    for body in [
        format!("  inst m1 = chan(x: 1) {bad};\n"),
        format!("  inst b = std.half_bridges(high: [q1], low: [q2]) {bad};\n"),
        format!("  bus i2c_main: I2c {{ controller: m.i2c1(..) }} {bad};\n"),
    ] {
        let (code, text) = refusal(&body);
        assert_eq!(code, "R10201", "{body}: {text}");
    }
}

#[test]
fn skipped_still_lists_testpoint() {
    let b = board(TP);
    assert!(b.skipped.iter().any(|s| s == "testpoint"));
}

#[test]
fn skipped_still_lists_assumed() {
    let b = board(NET);
    assert!(b.skipped.iter().any(|s| s == "assumed"));
}
