//! The set-name checks over the `error` items and the written sets of a file (quartzite 23.1):
//! `Q25812 error_set_name_clash`, `Q25813 error_set_undeclared`, and
//! `Q25814 error_member_payload_restated`, each at the position of its conformance case.

use quartzite_front::outcome::{
    SetFinding, TypeSyntax, check_error_sets, parse_error_item, parse_type,
};

/// The items of `src`, one `error` item per line, and the types of `tys`.
fn run(src: &str, tys: &[&str]) -> Vec<(SetFinding, (usize, usize))> {
    let mut items = Vec::new();
    let mut at = 0_u32;
    for line in src.lines() {
        items.push(parse_error_item(line, at).expect("item"));
        at += u32::try_from(line.len()).expect("len") + 1;
    }
    let types: Vec<TypeSyntax> = tys
        .iter()
        .map(|t| parse_type(t, 1000).expect("ty"))
        .collect();
    let refs: Vec<&TypeSyntax> = types.iter().collect();
    check_error_sets(&items, &refs)
        .into_iter()
        .map(|f| {
            let at = (f.span.start as usize, f.span.end as usize);
            (f, at)
        })
        .collect()
}

#[test]
fn a_second_set_of_the_same_name_is_q25812() {
    let src = "error CfgError = BadHeader | Crc;\nerror CfgError = Timeout;";
    let got = run(src, &[]);
    assert_eq!(got.len(), 1);
    let (f, at) = &got[0];
    assert_eq!((f.code, f.slug), ("Q25812", "error_set_name_clash"));
    assert_eq!(&src[at.0..at.1], "CfgError");
    assert!(at.0 > 33, "the second declaration, not the first");
    assert!(f.name == "CfgError" && f.note.contains("CfgError"));
}

#[test]
fn distinct_set_names_do_not_clash() {
    assert!(
        run(
            "error CfgError = BadHeader | Crc;\nerror LinkError = Timeout;",
            &[]
        )
        .is_empty()
    );
}

#[test]
fn a_bare_name_that_no_declaration_gives_is_q25813() {
    let got = run("", &["u8!CfgErr"]);
    assert_eq!(got.len(), 1);
    let (f, at) = &got[0];
    assert_eq!((f.code, f.slug), ("Q25813", "error_set_undeclared"));
    assert_eq!((f.name.as_str(), *at), ("CfgErr", (1003, 1009)));
}

#[test]
fn a_declared_set_or_member_or_a_written_group_resolves() {
    assert!(run("error CfgErr = Timeout;", &["u8!CfgErr"]).is_empty());
    assert!(run("error CfgErr = Timeout;", &["u8!Timeout"]).is_empty());
    assert!(run("", &["u8!auto", "?u8!auto", "u8!(Corrupt | Timeout)", "u8"]).is_empty());
    // a member named only in a parenthesized set is introduced there (23.1)
    assert!(run("", &["u8!(Corrupt | Timeout)", "u8!Corrupt"]).is_empty());
}

#[test]
fn a_set_is_found_through_a_prefix_constructor_and_an_optional() {
    assert_eq!(run("", &["[]u8!Nope", "?u8!Nope2", "&(u8!Nope3)"]).len(), 3);
}

#[test]
fn a_qualified_name_is_left_to_module_resolution() {
    assert!(run("", &["u8!parse.Version"]).is_empty());
}

#[test]
fn a_differing_payload_at_a_later_mention_is_q25814() {
    let src =
        "error ParseError = Corrupt | Version(u8);\nerror LoadError = ParseError | Version(u16);";
    let got = run(src, &[]);
    assert_eq!(got.len(), 1);
    let (f, at) = &got[0];
    assert_eq!(
        (f.code, f.slug),
        ("Q25814", "error_member_payload_restated")
    );
    assert_eq!(&src[at.0..at.1], "Version(u16)");
    assert!(f.note.contains("Version") && f.note.contains("u8") && f.note.contains("u16"));
}

#[test]
fn a_bare_or_identical_mention_agrees() {
    assert!(
        run(
            "error A = Corrupt | Version(u8);\nerror B = A | Version;",
            &[]
        )
        .is_empty()
    );
    assert!(
        run(
            "error A = Corrupt | Version(u8);\nerror B = A | Version( u8 );",
            &[]
        )
        .is_empty()
    );
}
