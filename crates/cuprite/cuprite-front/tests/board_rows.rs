//! The `testpoint` and `assumed(..)` rows are carried as records (cuprite 7.3, 7.5 E15, E16, E20).
//! The rows stay named in `skipped`: no check reads them yet, so the netlist stays incomplete.

use cuprite_front::{Board, Failure, Source, read_board};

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

#[test]
fn assumed_missing_expires_is_parse_failure() {
    let r = read("  net n: push_pull { a.1 } assumed(net_unreachable, because: \"x\");\n");
    assert!(matches!(r, Err(Failure::NotBuilt { .. })), "{r:?}");
}

#[test]
fn assumed_missing_because_is_parse_failure() {
    let r = read("  net n: push_pull { a.1 } assumed(net_unreachable, expires: \"2027-03-01\");\n");
    assert!(matches!(r, Err(Failure::NotBuilt { .. })), "{r:?}");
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
