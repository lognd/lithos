//! Outcome types and `error` items (quartzite 15.5, 23.1; decisions N14-M241 to N14-M251): the
//! grammar of `?T`, `T!E`, `?T!E`, `T!auto`, the grouping rules of the prefix constructors, the
//! spans of nested parenthesized forms (a later check reads them), the spelling refusals, and the
//! `error` item.

use quartzite_front::outcome::{
    ErrKind, Finding, TypeError, TypeKind, TypeSyntax, parse_error_item, parse_type,
};

fn ty(text: &str) -> TypeSyntax {
    parse_type(text, 0).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

fn refused(text: &str) -> Finding {
    match parse_type(text, 0) {
        Err(TypeError::Refused(f)) => f,
        other => panic!("{text}: want a refusal, got {other:?}"),
    }
}

fn at(t: &TypeSyntax) -> (u32, u32) {
    (t.span.start, t.span.end)
}

fn named(t: &TypeSyntax) -> &str {
    match &t.kind {
        TypeKind::Named(n) => n,
        other => panic!("want a name, got {other:?}"),
    }
}

#[test]
fn an_optional_is_an_outcome_with_an_empty_set() {
    let t = ty("?u8");
    assert_eq!(at(&t), (0, 3));
    let TypeKind::Optional(inner) = &t.kind else {
        panic!("{t:?}")
    };
    assert_eq!((named(inner), at(inner)), ("u8", (1, 3)));
}

#[test]
fn an_error_union_names_one_member_or_set() {
    let t = ty("u8!LookupError");
    let TypeKind::Outcome { optional, ok, errs } = &t.kind else {
        panic!("{t:?}")
    };
    assert!(!optional);
    assert_eq!(named(ok), "u8");
    assert_eq!(errs.kind, ErrKind::One("LookupError".to_owned()));
    assert_eq!((errs.span.start, errs.span.end), (2, 14));
}

#[test]
fn an_optional_error_union_is_flat() {
    let t = ty("?u8!LookupError");
    let TypeKind::Outcome { optional, ok, errs } = &t.kind else {
        panic!("{t:?}")
    };
    assert!(optional);
    assert_eq!((named(ok), at(ok)), ("u8", (1, 3)));
    assert_eq!(errs.kind, ErrKind::One("LookupError".to_owned()));
}

#[test]
fn the_inferred_set_is_auto() {
    for text in ["u8!auto", "?u8!auto", "u8 ! auto"] {
        let t = ty(text);
        let TypeKind::Outcome { errs, .. } = &t.kind else {
            panic!("{text}: {t:?}")
        };
        assert_eq!(errs.kind, ErrKind::Auto, "{text}");
    }
}

#[test]
fn one_parenthesized_set_holds_a_union() {
    let t = ty("u8!(A | B)");
    let TypeKind::Outcome { errs, .. } = &t.kind else {
        panic!("{t:?}")
    };
    let ErrKind::Group(ms) = &errs.kind else {
        panic!("{errs:?}")
    };
    let got: Vec<_> = ms
        .iter()
        .map(|m| (m.name.as_str(), m.span.start, m.span.end))
        .collect();
    assert_eq!(got, [("A", 4, 5), ("B", 8, 9)]);
}

#[test]
fn a_prefix_constructor_binds_to_the_ok_type_only() {
    // `[]T!E` is `([]T)!E`
    let t = ty("[]u8!E");
    let TypeKind::Outcome { ok, .. } = &t.kind else {
        panic!("{t:?}")
    };
    let TypeKind::Ctor { prefix, inner } = &ok.kind else {
        panic!("{ok:?}")
    };
    assert_eq!((prefix.as_str(), named(inner)), ("[]", "u8"));
}

#[test]
fn a_prefix_constructor_over_an_optional_holds_the_optional() {
    // `&?T` is `&(?T)`
    let t = ty("&?u8");
    let TypeKind::Ctor { prefix, inner } = &t.kind else {
        panic!("{t:?}")
    };
    assert_eq!(prefix, "&");
    assert!(matches!(inner.kind, TypeKind::Optional(_)), "{inner:?}");
}

#[test]
fn a_counted_array_of_an_optional_binds_inside_the_outcome() {
    // `[N]?T!E` is `([N](?T))!E`
    let t = ty("[4]?u8!E");
    let TypeKind::Outcome { optional, ok, .. } = &t.kind else {
        panic!("{t:?}")
    };
    assert!(!optional);
    let TypeKind::Ctor { prefix, inner } = &ok.kind else {
        panic!("{ok:?}")
    };
    assert_eq!(prefix, "[4]");
    assert!(matches!(inner.kind, TypeKind::Optional(_)), "{inner:?}");
}

#[test]
fn a_constructed_type_over_an_outcome_parenthesizes_it() {
    let t = ty("&mut (?u8!E)");
    let TypeKind::Ctor { prefix, inner } = &t.kind else {
        panic!("{t:?}")
    };
    assert_eq!(prefix, "&mut");
    let TypeKind::Paren(p) = &inner.kind else {
        panic!("{inner:?}")
    };
    assert!(matches!(p.kind, TypeKind::Outcome { optional: true, .. }));
    let t = ty("[](u8!E)");
    assert!(matches!(t.kind, TypeKind::Ctor { .. }), "{t:?}");
}

// The spans of the nested forms are what Q25830 optional_and_error_nested reports: its cases put
// `at` on the `(` of `(?u8)!LookupError` and of `?(u8!LookupError)`.
#[test]
fn a_nested_optional_keeps_the_span_of_its_parentheses() {
    let t = ty("(?u8)!LookupError");
    let TypeKind::Outcome { ok, .. } = &t.kind else {
        panic!("{t:?}")
    };
    let TypeKind::Paren(p) = &ok.kind else {
        panic!("{ok:?}")
    };
    assert_eq!(at(ok), (0, 5));
    assert!(matches!(p.kind, TypeKind::Optional(_)));
}

#[test]
fn a_nested_outcome_under_an_optional_keeps_the_span_of_its_parentheses() {
    let t = ty("?(u8!LookupError)");
    let TypeKind::Optional(inner) = &t.kind else {
        panic!("{t:?}")
    };
    assert_eq!(at(inner), (1, 17));
    assert!(
        matches!(&inner.kind, TypeKind::Paren(p) if matches!(p.kind, TypeKind::Outcome { .. }))
    );
}

#[test]
fn the_base_offset_moves_every_span() {
    let t = parse_type("(?u8)!auto", 20).expect("type");
    let TypeKind::Outcome { ok, errs, .. } = &t.kind else {
        panic!("{t:?}")
    };
    assert_eq!(at(ok), (20, 25));
    assert_eq!((errs.span.start, errs.span.end), (25, 30));
}

#[test]
fn an_unparenthesized_union_after_bang_is_q10208() {
    let f = refused("u8!A | B");
    assert_eq!(
        (f.code, f.slug),
        ("Q10208", "type_outcome_union_unparenthesized")
    );
    assert_eq!(f.fixit.as_deref(), Some("u8!(A | B)"));
}

#[test]
fn a_lone_bang_is_q10318() {
    let f = refused("u8!");
    assert_eq!(
        (f.code, f.slug),
        ("Q10318", "spelling_inferred_set_lone_bang")
    );
    assert_eq!(f.fixit.as_deref(), Some("u8!auto"));
}

#[test]
fn bang_question_is_q10324() {
    let f = refused("u8!?");
    assert_eq!(
        (f.code, f.slug),
        ("Q10324", "spelling_outcome_bang_question")
    );
}

#[test]
fn a_dotdot_inferred_argument_is_q10329() {
    let f = refused("Sensor<..>");
    assert_eq!((f.code, f.slug), ("Q10329", "spelling_inferred_arg_dotdot"));
    assert_eq!(f.fixit.as_deref(), Some("Sensor<auto>"));
    assert!(parse_type("int<0..=5>", 0).is_ok(), "a range is not `..`");
}

#[test]
fn a_none_member_of_a_set_is_q10301() {
    let f = refused("u8!(A | none)");
    assert_eq!((f.code, f.slug), ("Q10301", "spelling_outcome_none_member"));
}

#[test]
fn a_none_member_of_an_error_item_is_q10301() {
    for (src, at) in [
        ("error E = A | none;", 14),
        ("error E = none | A;", 10),
        ("error E = none;", 10),
    ] {
        match parse_error_item(src, 0) {
            Err(TypeError::Refused(f)) => {
                assert_eq!((f.code, f.slug), ("Q10301", "spelling_outcome_none_member"));
                assert_eq!((f.span.start, f.span.end), (at, at + 4), "{src}");
            }
            other => panic!("{src}: want a refusal, got {other:?}"),
        }
    }
    assert!(parse_error_item("error E = A | nonesuch;", 0).is_ok());
}

#[test]
fn text_that_is_no_type_is_unread() {
    for text in ["", "?", "u8!(", "u8!(A", "(u8", "u8)", "[4", "u8 u8"] {
        assert!(
            matches!(parse_type(text, 0), Err(TypeError::Unread(_))),
            "{text:?}: {:?}",
            parse_type(text, 0)
        );
    }
}

#[test]
fn an_error_item_lists_members_sets_and_payloads() {
    let src = "error ParseError = Corrupt | Version(u8) | Bad(at: usize, got: u8) | CfgError;";
    let e = parse_error_item(src, 0).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(e.name, "ParseError");
    let got: Vec<_> = e
        .members
        .iter()
        .map(|m| (m.name.as_str(), m.payload.as_deref()))
        .collect();
    assert_eq!(
        got,
        [
            ("Corrupt", None),
            ("Version", Some("u8")),
            ("Bad", Some("at: usize, got: u8")),
            ("CfgError", None),
        ]
    );
    let mut carrying = Vec::new();
    for m in &e.members {
        carrying.push(m.has_payload());
    }
    assert_eq!(carrying, [false, true, true, false]);
    assert_eq!((e.name_span.start, e.name_span.end), (6, 16));
    assert_eq!(
        (e.span.start, e.span.end),
        (0, u32::try_from(src.len()).unwrap())
    );
}

#[test]
fn an_error_item_without_members_or_semicolon_is_unread() {
    for src in ["error E = ;", "error E = A | B", "error = A;", "error E A;"] {
        assert!(
            matches!(parse_error_item(src, 0), Err(TypeError::Unread(_))),
            "{src}"
        );
    }
}

// ~P3XGQRF: the formatter keeps the outcome spellings as written and is idempotent on them.
#[test]
fn the_formatter_round_trips_outcome_types_and_error_items() {
    use regolith_syntax::{Product, fmt};
    let src = "error CfgError = BadHeader | Crc;\n\nfn f(r: (?u8)!CfgError) -> ?u8!CfgError;\n\nfn g() -> u8!auto;\n";
    let once = fmt(src, Some(Product::Quartzite));
    assert_eq!(once, src);
    assert_eq!(fmt(&once, Some(Product::Quartzite)), once);
}
