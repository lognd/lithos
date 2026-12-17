//! The `elements` row of a multi-element facet and the cathode pins of a diode (cuprite 7.3b
//! Multi-element parts, decisions N14-C78, N14-C151).

use cuprite_front::{Facet, Source, read_facets};

const HEAD: &str = r#"mpn: "X", maker: "m", package: "P", origin: .assumed, author: "t""#;

fn facet(class: &str, pins: &str, extra: &str) -> Facet {
    let text = format!(
        "facet f {{ {HEAD}, class: {class}, pins: {{ {pins} }}, {extra} }} source datasheet(page: 1, table: \"t\")\n"
    );
    let src = Source {
        path: "f.cupp",
        text: &text,
    };
    let mut all = read_facets(src).expect("a facet");
    assert_eq!(all.len(), 1);
    all.remove(0)
}

const DUAL: &str = "a1: { pads: [1], kind: passive }, a2: { pads: [2], kind: passive }, k: { pads: [3], kind: passive }";
const TWO: &str = "a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive }";

#[test]
fn elements_pairs_are_carried_in_source_order() {
    let f = facet("diode", DUAL, "elements: [a1 <-> k, a2 <-> k]");
    let want = [("a1", "k"), ("a2", "k")].map(|(a, b)| (a.to_owned(), b.to_owned()));
    assert_eq!(f.elements, want);
}

#[test]
fn a_diode_names_the_second_pin_of_each_element_as_a_cathode() {
    let f = facet("diode", DUAL, "elements: [a1 <-> k, a2 <-> k]");
    assert_eq!(f.cathodes(), ["k"]);
}

#[test]
fn a_two_pin_diode_names_k_as_its_cathode() {
    let two = facet("diode", TWO, "");
    assert!(two.elements.is_empty());
    assert_eq!(two.cathodes(), ["k"]);
}

#[test]
fn only_a_diode_class_has_cathodes() {
    let r = facet(
        "resistor",
        "p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive }",
        "",
    );
    assert!(r.cathodes().is_empty());
}

#[test]
fn elements_that_are_not_a_pair_list_are_not_carried() {
    let f = facet("diode", DUAL, "elements: 2");
    assert!(f.elements.is_empty());
}

fn fixture_facet(name: &str) -> Facet {
    let text = include_str!("../../../../conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp");
    let src = Source {
        path: "facets.cupp",
        text,
    };
    let all = read_facets(src).expect("fixture facets");
    all.into_iter().find(|f| f.name == name).expect(name)
}

#[test]
fn the_fixture_dual_diode_reads_its_elements_and_one_cathode() {
    let cc = fixture_facet("fx_diode_cc");
    assert_eq!(cc.elements.len(), 2);
    assert_eq!(cc.cathodes(), ["k"]);
}

#[test]
fn the_fixture_single_diode_has_no_elements_and_cathode_k() {
    let one = fixture_facet("fx_diode");
    assert!(one.elements.is_empty());
    assert_eq!(one.cathodes(), ["k"]);
}

#[test]
fn a_common_cathode_has_one_anode_per_element() {
    let f = facet("diode", DUAL, "elements: [a1 <-> k, a2 <-> k]");
    assert_eq!(f.anodes_of("k"), ["a1", "a2"]);
    assert!(f.anodes_of("a1").is_empty());
}

#[test]
fn a_two_pin_diode_has_the_anode_a() {
    assert_eq!(facet("diode", TWO, "").anodes_of("k"), ["a"]);
}
