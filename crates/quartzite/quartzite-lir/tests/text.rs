//! The canonical `LIR@1` text (quartzite 29.5.7 Grammar, Canonical text; LV10). Test plan v0 rows 1, 2.

mod common;

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_lir::{LirRule, Symbol, parse_unit, print_unit};

/// The skeleton `app` unit of 29.5.7, byte for byte.
const SKELETON_APP: &str = "lir 1
unit app context main
space mem bits 32
fn @tick() -> void {
b0():
    v0: i32 = iconst 1207960592
    v1: i32 = load mem volatile v0
    v2: i32 = iconst 1
    v3: i32 = xor v1, v2
    v4: i32 = iconst 1207960596
    store mem mmio1 v4, v3
    ret
}
span @tick b0.0 app.qz:3:5
span @tick b0.1 app.qz:3:5
span @tick b0.2 app.qz:4:5
span @tick b0.3 app.qz:4:5
span @tick b0.4 app.qz:5:5
span @tick b0.5 app.qz:5:5
span @tick b0.6 app.qz:6:1
";

/// Row 1 (LV10): `print_unit(parse_unit(t)) == t` on every canonical unit of the corpus.
#[test]
fn print_of_parse_is_identity_on_the_corpus() {
    let units = common::canonical_units();
    assert!(
        units.iter().any(|(l, _)| l.starts_with("lir/accept/")),
        "corpus: lir/accept is empty"
    );
    let mut all = units;
    all.push((
        "spec 29.5.7 skeleton app".to_owned(),
        SKELETON_APP.as_bytes().to_vec(),
    ));
    for (label, bytes) in &all {
        let unit = common::parse(label, bytes);
        let printed = print_unit(&unit);
        assert_eq!(
            String::from_utf8_lossy(&printed),
            String::from_utf8_lossy(bytes),
            "{label}: print_unit(parse_unit(t)) != t"
        );
        // A second round trip is the identity too.
        assert_eq!(
            common::parse(label, &printed),
            unit,
            "{label}: parse of print differs"
        );
    }
}

/// Row 2 (LV10): a text that is not canonical is refused by `parse_unit`, naming LV10 and the unit.
#[test]
fn a_noncanonical_text_is_refused_lv10() {
    let cases: Vec<_> = corpus::cases(CaseKind::LirRefuse)
        .into_iter()
        .filter(|c| common::refuse_rule(c) == LirRule::LV10)
        .collect();
    assert!(!cases.is_empty(), "corpus: no lir/refuse/LV10_* case");
    for c in &cases {
        let expect = corpus::read_refuse_expect(&c.path).unwrap();
        let units = corpus::read_units(&c.path).unwrap();
        let (_, bytes) = units
            .iter()
            .find(|(n, _)| *n == expect.unit)
            .unwrap_or_else(|| panic!("corpus: {}: no unit `{}`", c.name, expect.unit));
        match parse_unit(bytes) {
            Ok(_) => panic!("{}: parse_unit accepted a non-canonical text", c.name),
            Err(r) => {
                assert_eq!(r.rule, LirRule::LV10, "{}: {r:?}", c.name);
                assert_eq!(
                    r.unit,
                    Symbol::new(expect.unit.as_str()),
                    "{}: {r:?}",
                    c.name
                );
            }
        }
    }

    // In-process variants of the canonical skeleton unit, each breaking one 29.5.7 layout rule.
    let base = SKELETON_APP;
    let variants: [(&str, String); 6] = [
        ("no final line feed", base.trim_end_matches('\n').to_owned()),
        ("two final line feeds", format!("{base}\n")),
        ("CR LF line ends", base.replace('\n', "\r\n")),
        ("leading space", format!(" {base}")),
        (
            "three-space indent",
            base.replacen("    ret\n", "   ret\n", 1),
        ),
        (
            "double space",
            base.replacen("xor v1, v2", "xor v1,  v2", 1),
        ),
    ];
    for (what, text) in &variants {
        assert_ne!(text.as_str(), base, "{what}: variant equals the base");
        match parse_unit(text.as_bytes()) {
            Ok(_) => panic!("{what}: parse_unit accepted a non-canonical text"),
            Err(r) => assert_eq!(r.rule, LirRule::LV10, "{what}: {r:?}"),
        }
    }
}
