//! The reader of `match` arms over outcome values and of the `error.Name` / `error.Name(x)`
//! expression forms (quartzite 15.5, 23.1): the arm kinds `ok(v)`, `ok`, `none`, `error(e)`,
//! `error.Name`, `error.Name(v)` and `_`, each with its span, and the forms the spec says do not
//! parse.

use quartzite_front::outcome::{ArmPattern, MatchSyntax, TypeError, parse_error_expr, parse_match};

fn read(text: &str) -> MatchSyntax {
    parse_match(text, 0).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

fn pat(text: &str, n: usize) -> ArmPattern {
    read(text).arms[n].pattern.kind.clone()
}

const ALL: &str = "match r { ok(v) => v, none => 0, error(e) => 1, error.Timeout => 2, \
                   error.Version(x) => x, _ => 3 }";

#[test]
fn the_flat_arm_kinds_are_read_in_order() {
    let m = read(ALL);
    assert_eq!(m.arms.len(), 6);
    assert!(matches!(&m.arms[0].pattern.kind, ArmPattern::Ok(Some(b)) if b.name == "v"));
    assert_eq!(m.arms[1].pattern.kind, ArmPattern::None);
    assert!(matches!(&m.arms[2].pattern.kind, ArmPattern::ErrorAny(b) if b.name == "e"));
    assert!(matches!(
        &m.arms[3].pattern.kind,
        ArmPattern::ErrorMember { name, binding: None, .. } if name == "Timeout"
    ));
    assert!(matches!(
        &m.arms[4].pattern.kind,
        ArmPattern::ErrorMember { name, binding: Some(b), .. } if name == "Version" && b.name == "x"
    ));
    assert_eq!(m.arms[5].pattern.kind, ArmPattern::Wild);
}

#[test]
fn every_arm_keeps_its_spans() {
    let m = read(ALL);
    let slice = |s: regolith_syntax::Span| &ALL[s.start as usize..s.end as usize];
    assert_eq!(slice(m.span), ALL);
    assert_eq!(slice(m.scrutinee), "r");
    let texts: Vec<_> = m
        .arms
        .iter()
        .map(|a| (slice(a.pattern.span), slice(a.body)))
        .collect();
    assert_eq!(
        texts,
        [
            ("ok(v)", "v"),
            ("none", "0"),
            ("error(e)", "1"),
            ("error.Timeout", "2"),
            ("error.Version(x)", "x"),
            ("_", "3"),
        ]
    );
    assert_eq!(slice(m.arms[0].span), "ok(v) => v");
}

#[test]
fn a_bare_ok_arm_with_a_block_body_is_the_void_form() {
    let m = read("match r { ok => {}, error(e) => return e }");
    assert_eq!(m.arms[0].pattern.kind, ArmPattern::Ok(None));
    assert!(m.arms[0].block);
    assert!(!m.arms[1].block);
}

#[test]
fn a_block_body_may_hold_commas_and_nested_braces() {
    let t = "match f(a, b) {\n ok(v) => { g(v, 1); if v { h(); } },\n _ => 0,\n}";
    let m = read(t);
    assert_eq!(m.arms.len(), 2);
    let s = m.scrutinee;
    assert_eq!(&t[s.start as usize..s.end as usize], "f(a, b)");
    let b = m.arms[0].body;
    assert_eq!(
        &t[b.start as usize..b.end as usize],
        "{ g(v, 1); if v { h(); } }"
    );
}

#[test]
fn the_base_offset_moves_every_arm_span() {
    let m = parse_match("match r { none => 0 }", 100).expect("match");
    assert_eq!(m.arms[0].pattern.span.start, 110);
    assert_eq!(m.arms[0].pattern.span.end, 114);
}

#[test]
fn error_none_and_a_qualified_member_are_not_patterns() {
    // `none` is not an error name (23.1): `error.none` does not parse
    for text in [
        "match r { a.b => 0 }",
        "match r { ok(v, w) => 0 }",
        "match r { => 0 }",
        "match r { ok(v) 0 }",
        "match r ok(v) => 0",
    ] {
        assert!(
            matches!(parse_match(text, 0), Err(TypeError::Unread(_))),
            "{text}"
        );
    }
}

#[test]
fn a_pattern_kind_is_read_alone_from_a_one_arm_match() {
    assert_eq!(pat("match r { none => 0 }", 0), ArmPattern::None);
}

#[test]
fn error_name_and_error_name_with_a_payload_are_expressions() {
    let e = parse_error_expr("error.Version(found)", 10).expect("expr");
    assert_eq!(e.name, "Version");
    assert_eq!((e.span.start, e.span.end), (10, 30));
    assert_eq!((e.name_span.start, e.name_span.end), (16, 23));
    let p = e.payload.expect("payload");
    assert_eq!((p.start, p.end), (24, 29));
}

#[test]
fn error_name_alone_is_an_expression_without_a_payload() {
    let e = parse_error_expr("error.Timeout", 0).expect("expr");
    assert_eq!(e.name, "Timeout");
    assert!(e.payload.is_none());
}

#[test]
fn an_error_expression_that_does_not_parse_is_unread() {
    for text in [
        "error",
        "error.",
        "error.A.B",
        "error.A(",
        "error.A x",
    ] {
        assert!(
            matches!(parse_error_expr(text, 0), Err(TypeError::Unread(_))),
            "{text}"
        );
    }
}

#[test]
fn error_none_is_the_removed_spelling_q10301() {
    match parse_error_expr("error.none", 10) {
        Err(TypeError::Refused(f)) => {
            assert_eq!((f.code, f.slug), ("Q10301", "spelling_outcome_none_member"));
            assert_eq!((f.span.start, f.span.end), (16, 20));
        }
        other => panic!("want a refusal, got {other:?}"),
    }
    match parse_match("match r { error.none => 0 }", 0) {
        Err(TypeError::Refused(f)) => {
            assert_eq!((f.code, f.slug), ("Q10301", "spelling_outcome_none_member"));
            assert_eq!((f.span.start, f.span.end), (18, 22));
        }
        other => panic!("want a refusal, got {other:?}"),
    }
}
