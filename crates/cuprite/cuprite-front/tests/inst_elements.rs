//! The `high` and `low` arguments of `std.half_bridges` are lists of elements; an element is
//! one FET part or a list of FET parts (paralleled FETs), decisions N14-L623 and N14-L646.

use cuprite_front::{Failure, Inst, Source, read_board};
use regolith_diag::{Registry, render_json};

/// The lines every board declares before its parts.
const HEAD: &str = "  boundary { temp_amb: -20degC..=50degC source \"case fixture\" }\n  derating: none;\n  layout: none source \"case fixture\";\n  power_mode run;\n";

/// A board holding one instance with the argument text `args`.
fn read(args: &str) -> Result<Vec<Inst>, Failure> {
    let text = format!("board t rev a {{\n{HEAD}  inst b = std.half_bridges({args});\n}}\n");
    let src = Source {
        path: "t.cup",
        text: &text,
    };
    read_board(src).map(|b| b.insts)
}

fn elements(inst: &Inst, key: &str) -> Vec<Vec<String>> {
    let hit = inst.elements.iter().find(|(k, _)| k == key);
    hit.map(|(_, v)| v.clone()).unwrap_or_default()
}

fn words(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| r.iter().map(|w| (*w).to_owned()).collect())
        .collect()
}

/// The registered code of a refusal, with the 1-based column of its span.
fn refused(args: &str) -> (String, u64) {
    match read(args) {
        Err(Failure::User(d)) => {
            let j = render_json(&d[0], Registry::builtin()).expect("registered");
            let code = j["code"].as_str().unwrap_or_default().to_owned();
            (code, j["span"]["col"].as_u64().unwrap_or(0))
        }
        other => panic!("expected a registered refusal, got {other:?}"),
    }
}

#[test]
fn nested_list_parses_to_elements() {
    let insts = read("driver: drv, high: [[q[0], q[6]], q[2], q[4]], low: [q[1], q[3], q[5]]")
        .expect("reads");
    let b = &insts[0];
    assert_eq!(
        elements(b, "high"),
        words(&[&["q[0]", "q[6]"], &["q[2]"], &["q[4]"]])
    );
    assert_eq!(
        elements(b, "low"),
        words(&[&["q[1]"], &["q[3]"], &["q[5]"]])
    );
    assert_eq!(elements(b, "driver"), words(&[&["drv"]]));
}

#[test]
fn flat_args_are_the_flat_view_of_the_elements() {
    let insts = read("driver: drv, high: [[q[0], q[6]], q[2]], low: [q[1], q[3]]").expect("reads");
    let args = &insts[0].args;
    let high = args.iter().find(|(k, _)| k == "high").expect("high");
    assert_eq!(high.1, ["q[0]", "q[6]", "q[2]"]);
}

#[test]
fn flat_reads_the_words_of_an_argument_in_order() {
    let insts = read("driver: drv, high: [[q[0], q[6]], q[2]], low: [q[1], q[3]]").expect("reads");
    let inst: &Inst = &insts[0];
    assert_eq!(inst.flat("high"), ["q[0]", "q[6]", "q[2]"]);
}

#[test]
fn flat_of_an_unwritten_argument_is_empty() {
    let insts = read("driver: drv, high: [q[0]], low: [q[1]]").expect("reads");
    let inst: &Inst = &insts[0];
    assert!(inst.flat("absent").is_empty());
}

#[test]
fn bare_and_singleton_list_are_equal() {
    let bare = read("driver: drv, high: [q[0], q[2]], low: [q[1], q[3]]").expect("reads");
    let one = read("driver: drv, high: [[q[0]], [q[2]]], low: [[q[1]], [q[3]]]").expect("reads");
    assert_eq!(bare[0].elements, one[0].elements);
    assert_eq!(bare[0].args, one[0].args);
}

#[test]
fn a_trailing_comma_is_accepted_as_in_every_list() {
    let insts =
        read("driver: drv, high: [[q[0], q[6],], q[2],], low: [q[1], q[3],]").expect("reads");
    assert_eq!(
        elements(&insts[0], "high"),
        words(&[&["q[0]", "q[6]"], &["q[2]"]])
    );
}

#[test]
fn empty_list_is_r10201() {
    let (code, _) = refused("driver: drv, high: [], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn empty_inner_list_alone_is_r10201() {
    let (code, _) = refused("driver: drv, high: [[]], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn empty_inner_list_after_an_element_is_r10201() {
    let (code, _) = refused("driver: drv, high: [q[0], []], low: [q[1], q[3]]");
    assert_eq!(code, "R10201");
}

#[test]
fn three_deep_is_r10201() {
    let (code, _) = refused("driver: drv, high: [[[q[0]]]], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn doubled_comma_is_r10201() {
    let (code, _) = refused("driver: drv, high: [[q[0],, q[6]], q[2]], low: [q[1], q[3]]");
    assert_eq!(code, "R10201");
}

#[test]
fn pin_in_inner_list_element_is_r10201() {
    let (code, _) = refused("driver: drv, high: [[q[0].g, q[6]]], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn pin_in_bare_element_is_r10201() {
    let (code, _) = refused("driver: drv, high: [q[0].g], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn non_part_word_in_element_is_r10201() {
    let (code, _) = refused("driver: drv, high: [[1, q[6]]], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn nested_list_in_driver_is_r10201() {
    let (code, _) = refused("driver: [[drv]], high: [q[0]], low: [q[1]]");
    assert_eq!(code, "R10201");
}

#[test]
fn the_refusal_names_the_offending_token() {
    // `driver: drv, high: [[q[0].g` -- the `.` after `q[0]` is col 36 of line 2 (2 spaces,
    // `inst b = std.half_bridges(` is 26 chars).
    let (_, col) = refused("driver: drv, high: [[q[0].g]], low: [q[1]]");
    let line = "  inst b = std.half_bridges(driver: drv, high: [[q[0]";
    assert_eq!(col, u64::try_from(line.len() + 1).expect("small"));
}

#[test]
fn a_chopper_keeps_single_elements() {
    let text = format!(
        "board t rev a {{\n{HEAD}  inst c = std.chopper(r: r_b, high: q[0], low: q[1], driver: d);\n}}\n"
    );
    let b = read_board(Source {
        path: "t.cup",
        text: &text,
    })
    .expect("reads");
    let c = &b.insts[0];
    assert_eq!(elements(c, "high"), words(&[&["q[0]"]]));
    assert_eq!(elements(c, "r"), words(&[&["r_b"]]));
}
