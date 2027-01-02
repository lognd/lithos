//! E13 `C51301 part_facts_differ` over the facets one identity is loaded with (cuprite 7.5 E13,
//! 7.3b), beyond the corpus cases.

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source};
use regolith_diag::{Registry, render_json};

const FX: &str = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");
const BOARD: &str = include_str!(
    "../../../../conformance/cuprite/C51301_part_facts_differ__identity_agrees/accept/src/board.cup"
);

/// The board with the `u1` line replaced by `part u1: <facet>;` under `use lib.fx.<facet>;`.
fn compile(facet: &str, facets: &str) -> Result<Compiled, Failure> {
    let board = BOARD
        .lines()
        .skip(1)
        .map(|l| {
            if l.trim_start().starts_with("part u1:") {
                format!("  part u1: {facet};")
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let text = format!("use lib.fx.{facet};\nuse lib.fx.fx_load;\n{board}");
    let fx = [(
        "lib.fx",
        Source {
            path: "lib.fx",
            text: facets,
        },
    )];
    compile_board(
        Source {
            path: "src/board.cup",
            text: &text,
        },
        &fx,
    )
}

fn refusal(out: Result<Compiled, Failure>) -> (String, String) {
    let Err(Failure::User(ds)) = out else {
        panic!("expected a refusal");
    };
    let [d] = ds.as_slice() else {
        panic!("{} diagnostics", ds.len());
    };
    let j = render_json(d, Registry::builtin()).expect("registered");
    (
        j["code"].as_str().unwrap_or_default().to_owned(),
        j["message"].as_str().unwrap_or_default().to_owned(),
    )
}

#[test]
fn a_package_that_differs_between_two_loaded_facets_is_refused_naming_the_identity() {
    let (code, message) = refusal(compile("fx_dup_pkg", FX));
    assert_eq!(code, "C51301");
    assert!(message.contains("lib.fx.fx_dup_pkg") && message.contains("package"));
}

#[test]
fn a_pin_set_that_differs_between_two_loaded_facets_is_refused_naming_the_pin_set() {
    let (code, message) = refusal(compile("fx_dup_pins", FX));
    assert_eq!(code, "C51301");
    assert!(message.contains("pin set"));
}

#[test]
fn two_loaded_facets_that_agree_are_accepted() {
    assert!(compile("fx_dup_same", FX).is_ok());
}

#[test]
fn the_order_the_pins_are_written_in_is_no_fact() {
    let one = FX.find("facet fx_dup_same").expect("fixture");
    let second = one + FX[one + 1..].find("facet fx_dup_same").expect("second") + 1;
    let (head, tail) = FX.split_at(second);
    let tail = tail.replacen(
        "pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },",
        "pins: { gnd: { pads: [3], kind: ground }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, in: { pads: [1], kind: power_in } },",
        1,
    );
    assert_ne!(tail, FX[second..], "the second facet was reordered");
    assert!(compile("fx_dup_same", &format!("{head}{tail}")).is_ok());
}
