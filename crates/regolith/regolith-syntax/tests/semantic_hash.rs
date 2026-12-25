//! The CANON K7 normaliser (`semantic_hash`, IC-AST): the vector of record
//! `vector_k7_01.json` byte for byte, invariance under trivia, comments, grouping parentheses
//! and `fmt`, and the K7 Tag table rows the vector does not cover.

use std::collections::BTreeMap;

use regolith_syntax::{
    NormaliseError, Product, Resolution, ResolveCtx, Sexp, Span, fmt, semantic_hash, semantic_sexp,
};

const VECTOR_K7: &str =
    include_str!("../../../../docs/spec/lithos/04_regolith/vectors/vector_k7_01.json");

/// A resolver over a map: plain names live in `quartzite:esc.current`, consts inline.
struct MapCtx {
    paths: BTreeMap<&'static str, String>,
    consts: BTreeMap<&'static str, Sexp>,
}

impl MapCtx {
    fn esc() -> Self {
        let mut paths = BTreeMap::new();
        for n in ["x", "a", "b", "c", "f", "g", "v", "p.q"] {
            paths.insert(n, format!("quartzite:esc.current.{n}"));
        }
        let mut consts = BTreeMap::new();
        consts.insert("K", Sexp::leaf("num", "3"));
        Self { paths, consts }
    }
}

impl ResolveCtx for MapCtx {
    fn resolve(&self, name: &str, _at: Span) -> Option<Resolution> {
        if let Some(c) = self.consts.get(name) {
            return Some(Resolution::Const(c.clone()));
        }
        self.paths.get(name).map(|p| Resolution::Path(p.clone()))
    }
}

fn sx(src: &str) -> Result<String, NormaliseError> {
    semantic_sexp(src, Some(Product::Quartzite), &MapCtx::esc()).map(|s| s.to_text())
}

fn hash(src: &str) -> String {
    semantic_hash(src, Some(Product::Quartzite), &MapCtx::esc())
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .to_prefixed()
}

/// Vector sources: `"x <= 1V  (also x <= 1000mV)"` is two sources with one hash.
fn sources(field: &str) -> Vec<String> {
    match field.split_once("  (also ") {
        Some((a, b)) => vec![a.to_owned(), b.trim_end_matches(')').to_owned()],
        None => vec![field.to_owned()],
    }
}

/// Known disagreements between the vector and the spec or unit table, reported, not papered
/// over: `ddegF` has no row in `registry/units.tsv` or the unit table, and K's registry kind
/// cell is `temperature (absolute; ..)`, so rule (3) names it `temperature`, not the vector's
/// `temperature_absolute`.
const KNOWN_GAPS: &[&str] = &[]; // ddegF and the K kind name closed by N14-L262

#[test]
fn vector_k7_01_byte_for_byte() {
    let v: serde_json::Value = serde_json::from_str(VECTOR_K7).unwrap();
    assert_eq!(v["domain_tag"], "lithos.k7.sexp");
    let mut checked = 0;
    for case in v["cases"].as_array().unwrap() {
        let want_sexp = case["sexp"].as_str().unwrap();
        let want_hash = case["hash"].as_str().unwrap();
        for src in sources(case["source"].as_str().unwrap()) {
            let got = sx(&src);
            if KNOWN_GAPS.contains(&src.as_str()) {
                assert_ne!(
                    got.as_deref().ok(),
                    Some(want_sexp),
                    "{src}: a known gap now passes; remove it from KNOWN_GAPS"
                );
                continue;
            }
            assert_eq!(got.as_deref(), Ok(want_sexp), "{src}");
            assert_eq!(hash(&src), want_hash, "{src}");
            checked += 1;
        }
    }
    assert_eq!(checked, 27 + 2 - KNOWN_GAPS.len());
}

#[test]
fn invariant_under_trivia_comments_and_parens() {
    let cases = [
        (
            "a + b * c",
            vec![
                "a+b*c",
                "a  +  b * c",
                "a +\n    b * c",
                "a + // note\n b * c",
                "(a + (b * c))",
                "((a) + b * (c))",
            ],
        ),
        (
            "x <= 30deg",
            vec![
                "x<=30deg",
                "(x) <= (30deg)",
                "x <=\t30deg",
                "x <=\r\n 30deg",
            ],
        ),
        (
            "x.within(0V..=1.2V)",
            vec![
                "x.within( 0V..=1.2V )",
                "x.within(\n    0V..=1.2V,\n)",
                "x.within((0V..=1.2V))",
            ],
        ),
        (
            "f(a, gain: 2)",
            vec![
                "f( a ,gain: 2 )",
                "f(\n    a,\n    gain: 2,\n)",
                "f((a), gain: (2))",
            ],
        ),
        (
            "not (a and b)",
            vec!["not(a and b)", "not ((a) and (b))", "not (a // c\n and b)"],
        ),
        ("1000", vec!["1_000", "1e3", "1000.0"]),
        ("1V", vec!["1000mV", "1[V]", "0.001kV"]),
    ];
    for (base, variants) in cases {
        let h = hash(base);
        for v in variants {
            assert_eq!(hash(v), h, "`{v}` vs `{base}`");
        }
    }
}

#[test]
fn invariant_under_fmt() {
    for src in [
        "a  +  b",
        "f(\n  a,\n      gain:   2,\n)",
        "x <=  0x0f",
        "c + 12345",
        "x.within(\n0V..=1.2V)",
    ] {
        let formatted = fmt(src, Some(Product::Quartzite));
        assert_eq!(hash(&formatted), hash(src), "{src:?} -> {formatted:?}");
    }
}

#[test]
fn no_folding_no_reordering() {
    assert_ne!(hash("a + b"), hash("b + a"));
    assert_ne!(hash("2 * 50Hz"), hash("100Hz"));
    assert_ne!(hash("a - b - c"), hash("a - (b - c)"));
    assert_ne!(hash("-x"), hash("0 - x"));
}

#[test]
fn tag_table_rows_beyond_the_vector() {
    let cases = [
        (
            "x ~ norm(1V)",
            "(dist (path \"quartzite:esc.current.x\") (call (name \"norm\") (qty (num \"1\") (dim \"A^-1*kg^1*m^2*s^-3\") (kind \"voltage\"))))",
        ),
        (
            "a orelse b",
            "(orelse (path \"quartzite:esc.current.a\") (path \"quartzite:esc.current.b\"))",
        ),
        (
            "a within ..=5ms",
            "(within (path \"quartzite:esc.current.a\") (range (op \"..=\") (nil) (qty (num \"0.005\") (dim \"s^1\") (kind \"time\"))))",
        ),
        (
            "a..",
            "(range (op \"..\") (path \"quartzite:esc.current.a\") (nil))",
        ),
        (
            "always a",
            "(temporal (op \"always\") (path \"quartzite:esc.current.a\"))",
        ),
        ("try a", "(try (path \"quartzite:esc.current.a\"))"),
        (
            "v[1]",
            "(index (path \"quartzite:esc.current.v\") (num \"1\"))",
        ),
        (
            "v[7:0]",
            "(slice (path \"quartzite:esc.current.v\") (num \"7\") (num \"0\"))",
        ),
        (
            "[a, 2]",
            "(list (path \"quartzite:esc.current.a\") (num \"2\"))",
        ),
        (
            "|t| t * a",
            "(lambda (list (name \"t\")) (bin (op \"*\") (name \"t\") (path \"quartzite:esc.current.a\")))",
        ),
        (
            "p.q.r",
            "(member (path \"quartzite:esc.current.p.q\") (name \"r\"))",
        ),
        (
            "g(.fast)",
            "(call (path \"quartzite:esc.current.g\") (name \"fast\"))",
        ),
        (
            "K * a",
            "(bin (op \"*\") (num \"3\") (path \"quartzite:esc.current.a\"))",
        ),
        (
            "a |> f",
            "(bin (op \"|>\") (path \"quartzite:esc.current.a\") (path \"quartzite:esc.current.f\"))",
        ),
        (
            "a implies b",
            "(bin (op \"implies\") (path \"quartzite:esc.current.a\") (path \"quartzite:esc.current.b\"))",
        ),
        ("\"a\\tb\\x41\\{\"", "(str \"a\tbA{\")"),
        ("0b101", "(bits \"3:5\")"),
        ("none", "(kw \"none\")"),
        ("-5", "(num \"-5\")"),
        (
            "&mut a",
            "(un (op \"&mut\") (path \"quartzite:esc.current.a\"))",
        ),
    ];
    for (src, want) in cases {
        assert_eq!(sx(src).as_deref(), Ok(want), "{src}");
    }
}

#[test]
fn refusals_are_errors_not_guesses() {
    // more than one expression, an unknown unit, an empty source
    assert!(sx("a b").is_err());
    assert!(sx("3furlongs").is_err());
    assert!(sx("").is_err());
}

/// Every whitespace gap of every vector source rewritten (wider, a line break, a comment and a
/// line break, CR LF), and the whole wrapped in parentheses: one hash.
#[test]
fn vector_sources_invariant_under_gap_rewrites() {
    let v: serde_json::Value = serde_json::from_str(VECTOR_K7).unwrap();
    let mut n = 0;
    for case in v["cases"].as_array().unwrap() {
        for src in sources(case["source"].as_str().unwrap()) {
            if KNOWN_GAPS.contains(&src.as_str()) {
                continue;
            }
            let h = hash(&src);
            for gap in ["   ", "\n    ", " // c\n ", "\r\n\t"] {
                let mutated = regolith_syntax::lex(&src)
                    .iter()
                    .map(|t| {
                        if t.kind == regolith_syntax::TokenKind::Whitespace {
                            gap.to_owned()
                        } else {
                            t.text(&src).to_owned()
                        }
                    })
                    .collect::<String>();
                assert_eq!(hash(&mutated), h, "{mutated:?} vs {src:?}");
                n += 1;
            }
            assert_eq!(hash(&format!("({src})")), h, "parenthesized {src}");
        }
    }
    assert!(n > 90);
}

/// `catch` is a handler like `orelse` (row R7-01) and has a node of its own in the K7 Tag table:
/// the same children under another tag, so the two words never share a hash.
#[test]
fn catch_has_a_node_of_its_own() {
    assert_eq!(
        sx("a catch b").unwrap(),
        "(catch (path \"quartzite:esc.current.a\") (path \"quartzite:esc.current.b\"))"
    );
    assert_eq!(
        sx("a orelse b").unwrap(),
        "(orelse (path \"quartzite:esc.current.a\") (path \"quartzite:esc.current.b\"))"
    );
    assert_ne!(hash("a catch b"), hash("a orelse b"));
}
