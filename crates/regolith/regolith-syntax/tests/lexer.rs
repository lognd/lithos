//! Lexer contract (lithos 3.2): lossless, never fails, one token per literal.

use regolith_syntax::{LineIndex, Span, TokenKind, lex};

fn kinds_texts(src: &str) -> Vec<(TokenKind, String)> {
    lex(src)
        .into_iter()
        .map(|t| (t.kind, t.text(src).to_owned()))
        .collect()
}

fn significant(src: &str) -> Vec<(TokenKind, String)> {
    kinds_texts(src)
        .into_iter()
        .filter(|(k, _)| !k.is_trivia())
        .collect()
}

fn assert_lossless(src: &str) {
    let toks = lex(src);
    let mut at = 0;
    for t in &toks {
        assert_eq!(t.span.start, at, "gap or overlap before {t:?} in {src:?}");
        assert!(t.span.end > t.span.start, "empty token {t:?}");
        at = t.span.end;
    }
    assert_eq!(at as usize, src.len());
}

#[test]
fn lossless_on_mixed_source() {
    let src = "//! scope doc\r\n/// item doc\nshared batt_mv: mV<u16> +/- auto = 0mV; // tail\n\tfn f() { x +|= 1; }\n";
    assert_lossless(src);
    let k = kinds_texts(src);
    assert_eq!(k[0], (TokenKind::InnerDocComment, "//! scope doc".into()));
    assert_eq!(k[1], (TokenKind::Newline, "\r\n".into()));
    assert_eq!(k[2], (TokenKind::DocComment, "/// item doc".into()));
    assert!(k.contains(&(TokenKind::Comment, "// tail".into())));
    assert!(k.contains(&(TokenKind::Whitespace, "\t".into())));
}

#[test]
fn quantity_literals_are_one_token() {
    for lit in [
        "16MHz",
        "3.3V",
        "9.81[m/s^2]",
        "1e-3[V*s/rad]",
        "1e-3",
        "2eV",
        "115_200",
        "5%",
        "-40degC",
    ] {
        let s = significant(lit);
        let s: Vec<_> = s.into_iter().filter(|(_, t)| t != "-").collect();
        assert_eq!(s.len(), 1, "{lit}: {s:?}");
        assert_eq!(s[0].0, TokenKind::Number, "{lit}");
    }
    assert_eq!(significant("0x1F")[0].0, TokenKind::Hex);
    assert_eq!(significant("0b0101")[0].0, TokenKind::Bin);
    assert_eq!(significant("0402")[0].0, TokenKind::Code);
    assert_eq!(significant("007")[0].0, TokenKind::BadNumber);
    assert_eq!(significant("0.5")[0].0, TokenKind::Number);
}

#[test]
fn ranges_split_from_numbers() {
    let s = significant("1..2 75degC..=80degC buf[..n]");
    let texts: Vec<&str> = s.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(
        texts,
        [
            "1", "..", "2", "75degC", "..=", "80degC", "buf", "[", "..", "n", "]"
        ]
    );
}

#[test]
fn operators_take_the_longest_match() {
    let s = significant("a +|= b <-> c ..= #( #![x] #[y] -> => := +/- != |> +% /_");
    let texts: Vec<&str> = s
        .iter()
        .filter(|(k, _)| *k == TokenKind::Punct)
        .map(|(_, t)| t.as_str())
        .collect();
    assert_eq!(
        texts,
        [
            "+|=", "<->", "..=", "#(", "#![", "]", "#[", "]", "->", "=>", ":=", "+/-", "!=", "|>",
            "+%", "/_"
        ]
    );
}

#[test]
fn strings_and_refused_strings() {
    assert_eq!(significant(r#""batt {v:mV}\n""#)[0].0, TokenKind::String);
    assert_eq!(
        significant(r#""a {x.y:.2mV} \{ \x41""#)[0].0,
        TokenKind::String
    );
    // unclosed on its line: error token up to the line end, next line lexes normally
    let s = significant("\"abc\nx;");
    assert_eq!(s[0], (TokenKind::Error, "\"abc".into()));
    assert_eq!(s[1], (TokenKind::Word, "x".into()));
    // bad escape, stray brace
    assert_eq!(significant(r#""\q""#)[0].0, TokenKind::Error);
    assert_eq!(significant(r#""a{b""#)[0].0, TokenKind::Error);
    assert_eq!(significant(r#""a}b""#)[0].0, TokenKind::Error);
    // non-ASCII is legal inside a string only
    assert_eq!(significant("\"ohm \u{3a9}\"")[0].0, TokenKind::String);
}

#[test]
fn bytes_outside_the_table_are_error_tokens() {
    let s = significant("x = \u{3a9};");
    assert!(s.contains(&(TokenKind::Error, "\u{3a9}".into())));
    assert_eq!(significant("a\rb")[1].0, TokenKind::Error);
    assert_eq!(significant("'")[0].0, TokenKind::Unknown);
    assert_lossless("a \u{3a9}\u{3a9} \r b '");
}

#[test]
fn date_only_after_at() {
    let s = significant("use std@2026-01;");
    assert_eq!(s[3], (TokenKind::Date, "2026-01".into()));
    assert_eq!(
        significant("2026-01")[0],
        (TokenKind::Number, "2026".into())
    );
}

#[test]
fn member_after_dot_may_start_with_a_digit() {
    let s = significant("j3.3 cfg.8n1");
    let texts: Vec<_> = s.iter().map(|(k, t)| (*k, t.as_str())).collect();
    assert_eq!(
        texts,
        [
            (TokenKind::Word, "j3"),
            (TokenKind::Punct, "."),
            (TokenKind::Word, "3"),
            (TokenKind::Word, "cfg"),
            (TokenKind::Punct, "."),
            (TokenKind::Word, "8n1"),
        ]
    );
}

#[test]
fn line_col_counts_lines_and_chars() {
    let src = "ab\n\tcd\r\nef";
    let ix = LineIndex::new(src);
    assert_eq!(ix.line_col(0).to_string(), "1:1");
    assert_eq!(ix.line_col(4).to_string(), "2:2");
    assert_eq!(ix.line_col(8).to_string(), "3:1");
    assert_eq!(Span::new(3, 5).text(src), "\tc");
}

#[test]
fn at_glued_both_sides_makes_a_revision_not_a_unit() {
    // `Dev@2[Open]`: the digits are a revision, the bracket is not the unit of a number
    assert_lossless("fn f(d: Dev@2[Open]) { }");
    assert_eq!(
        significant("Dev@2[Open]"),
        [
            (TokenKind::Word, "Dev".into()),
            (TokenKind::Punct, "@".into()),
            (TokenKind::Number, "2".into()),
            (TokenKind::Punct, "[".into()),
            (TokenKind::Word, "Open".into()),
            (TokenKind::Punct, "]".into()),
        ]
    );
    // with a space on either side the bracket stays the unit of the number
    for src in ["x @ 2[V]", "Dev @2[Open]", "x@ 2[V]"] {
        assert_lossless(src);
        let n = significant(src);
        assert!(
            n.iter()
                .any(|(k, t)| *k == TokenKind::Number && t.ends_with(']')),
            "{src}: {n:?}"
        );
    }
}
