//! E3 and E10 `C51002 bus_rise_time_slow`: the rise time of a bus net is checked from the bus
//! limit its members state, with no `require` line written (cuprite 7.5). The boards are the
//! conformance cases `C51002_bus_rise_time_slow__*`; these tests read what the corpus cannot
//! express, the not-checked list and the single diagnostic.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");

const HEAD: &str =
    "use lib.fx.fx_i2c_od;\nuse lib.fx.fx_i2c_odt;\nuse lib.fx.fx_i2c_c;\nuse lib.fx.fx_i2c_t;\n";

const HELD: [&str; 2] = [
    include_str!(
        "../../../../conformance/cuprite/C51002_bus_rise_time_slow__no_require_held/refuse/src/board.cup"
    ),
    include_str!(
        "../../../../conformance/cuprite/C51002_bus_rise_time_slow__no_require_held/accept/src/board.cup"
    ),
];
const TWO_NETS: &str = include_str!(
    "../../../../conformance/cuprite/C51002_bus_rise_time_slow__no_require_over_two_nets/refuse/src/board.cup"
);
const NO_LIMIT: &str = include_str!(
    "../../../../conformance/cuprite/C51002_bus_rise_time_slow__no_limit_named_accept/accept/src/board.cup"
);
const NO_PARASITIC: &str = include_str!(
    "../../../../conformance/cuprite/C51002_bus_rise_time_slow__parasitic_missing_unproved/accept/src/board.cup"
);

fn compile(text: &str) -> Result<Compiled, Failure> {
    let facets = [(
        "lib.fx",
        Source {
            path: "lib.fx",
            text: FX,
        },
    )];
    let text = format!("{HEAD}{text}");
    compile_board(
        Source {
            path: "src/board.cup",
            text: &text,
        },
        &facets,
    )
}

/// Code, net word and message of a one-diagnostic refusal.
fn refusal(out: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal, got {out:?}");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    (text(&j["code"]), text(&j["message"]))
}

fn named(out: &Compiled, what: &str) -> usize {
    out.skipped.iter().filter(|s| *s == what).count()
}

#[test]
fn rise_over_is_refused_without_require() {
    for text in HELD {
        assert!(!text.contains("require"), "the case writes no require line");
    }
    // 10 kohm: 513 ns over 300 ns
    let (code, message) = refusal(compile(HELD[0]));
    assert_eq!(code, "C51002");
    assert!(
        message.contains("sda1") && message.contains("i2c1"),
        "{message}"
    );
}

#[test]
fn rise_checked_without_require() {
    // 2.2 kohm: 113 ns inside 300 ns; a held net is checked, not named
    let out = compile(HELD[1]).expect("113 ns is inside 300 ns");
    assert_eq!(named(&out, "pull_rise_time"), 0);
}

#[test]
fn rise_over_two_modes_one_diagnostic() {
    // both nets of the bus are too slow: one diagnostic, at the first net in source order
    let (code, message) = refusal(compile(TWO_NETS));
    assert_eq!(code, "C51002");
    assert!(
        message.contains("sda1") && !message.contains("scl1"),
        "{message}"
    );
}

#[test]
fn rise_no_limit_stays_named() {
    // the same 10 kohm pull, but no member states `rise_time_max`: not checked, named once
    let out = compile(NO_LIMIT).expect("a net with no stated limit compiles");
    assert_eq!(named(&out, "pull_rise_time"), 1);
}

#[test]
fn rise_missing_parasitic_is_unproved() {
    // a limit is stated but the net has no `parasitic` row: the bound is not computable, so the
    // net is named, never passed silently
    assert!(!NO_PARASITIC.contains("parasitic"));
    let out = compile(NO_PARASITIC).expect("one pull with a missing fact is named");
    assert_eq!(named(&out, "pull_rise_time"), 1);
}
