//! Stage 3 of the syntax crate: the CST checks over body kinds (rule T, `R10211
//! terminator_mismatch`, the code-body `key: value` refusal), the lexical-table report
//! `R10107 line_end_or_tab_noncanonical`, the kernel directive table (`R10202
//! directive_unknown`, `R10203 directive_target_invalid`) and AST lowering (IC-AST: items,
//! directives, waivers, docs, `use` headers, spans).

#![allow(non_snake_case)]

use regolith_syntax::{
    AstEntry, BodyKind, EntryKind, KeywordTable, Level, LineIndex, Product, lower, parse,
};

const QZ: Option<Product> = Some(Product::Quartzite);
const CUP: Option<Product> = Some(Product::Cuprite);
const GLN: Option<Product> = Some(Product::Galena);

/// The first diagnostic of `src` is `code` at `line:col`.
fn refuse(src: &str, p: Option<Product>, code: &str, line: u32, col: u32) {
    let r = parse(src, p);
    assert_eq!(r.cst.print(src), src);
    let d = r
        .diagnostics
        .first()
        .unwrap_or_else(|| panic!("{src}: parses"));
    let at = LineIndex::new(src).line_col(d.span.start);
    assert_eq!(
        (d.code, at.line, at.col),
        (code, line, col),
        "{src}: {}",
        d.render(&LineIndex::new(src))
    );
}

fn accept(src: &str, p: Option<Product>) {
    let r = parse(src, p);
    assert_eq!(r.cst.print(src), src);
    assert!(
        r.diagnostics.is_empty(),
        "{src}: {:?}",
        r.diagnostics
            .iter()
            .map(|d| d.render(&LineIndex::new(src)))
            .collect::<Vec<_>>()
    );
}

#[test]
fn body_kinds_come_from_the_registry() {
    let t = KeywordTable::builtin();
    assert_eq!(t.body_kind(Product::Quartzite, "fn"), BodyKind::Code);
    assert_eq!(
        t.body_kind(Product::Quartzite, "interrupt fn"),
        BodyKind::Code
    );
    assert_eq!(t.body_kind(Product::Cuprite, "board"), BodyKind::Statements);
    assert_eq!(t.body_kind(Product::Galena, "regmap"), BodyKind::Rows);
    assert_eq!(t.body_kind(Product::Quartzite, "region"), BodyKind::Record);
    // `-` and no row are record bodies
    assert_eq!(t.body_kind(Product::Cuprite, "part"), BodyKind::Record);
    // kernel rows count for every product
    assert_eq!(t.body_kind(Product::Hematite, "test"), BodyKind::Statements);
}

#[test]
fn R10211_terminator_mismatch__refuse() {
    // a statements body: a setting line ends with `;`
    refuse(
        "board t rev a {\n    derating: none,\n}",
        CUP,
        "R10211",
        2,
        19,
    );
    // a rows body
    refuse("regmap r {\n    ctrl: rw Ctrl,\n}", GLN, "R10211", 2, 18);
    // a record body: a `key: value` entry ends with `,`
    refuse(
        "region r {\n    base: 0x2000;\n    size: 4;\n}",
        QZ,
        "R10211",
        2,
        17,
    );
    // a declaration ends at its `}` or with `;`
    refuse(
        "board t rev a {\n    part a: fx_out,\n}",
        CUP,
        "R10211",
        2,
        19,
    );
}

#[test]
fn R10211_terminator_mismatch__accept() {
    accept(
        "board t rev a {\n    ambient { temp: -20degC..=60degC source \"case\" }\n    derating: none;\n    part a: fx_out;\n    net n: push_pull { a.o, b.i }\n}",
        CUP,
    );
    accept("regmap r {\n    ctrl: rw Ctrl;\n}", GLN);
    // the last entry of a record may omit `,`
    accept("region r {\n    base: 0x2000,\n    size: 4\n}", QZ);
    // a declaration with a `{ }` body may take a `;` (decision U-D67)
    accept("board t rev a {\n    part a: fx_out { };\n}", CUP);
}

#[test]
fn R10201_syntax_unexpected__code_body_key_value() {
    refuse("fn f() {\n    x: 1;\n}", QZ, "R10201", 2, 5);
    accept("fn f() {\n    x = 1;\n}", QZ);
}

#[test]
fn R10107_line_end_or_tab_noncanonical__refuse() {
    let r = parse("let a = 1;\r\nlet b = 2;\r\n", QZ);
    assert_eq!(r.diagnostics.len(), 1, "once per file");
    let d = &r.diagnostics[0];
    assert_eq!((d.code, d.slug), ("R10107", "line_end_or_tab_noncanonical"));
    assert_eq!(d.level(), Level::Report);
    assert_eq!(
        LineIndex::new("let a = 1;\r\n").line_col(d.span.start).col,
        11
    );
    refuse("let a = 1;\n\tlet b = 2;", QZ, "R10107", 2, 1);
    // a TAB in a comment counts
    refuse("let a = 1; //\tnote\n", QZ, "R10107", 1, 14);
}

#[test]
fn R10107_line_end_or_tab_noncanonical__accept() {
    // a TAB inside a string is not trivia
    accept("let a = \"x\ty\";\n", QZ);
    let r = parse("let a = 1;\n", QZ);
    assert!(r.diagnostics.is_empty());
}

#[test]
fn level_of_errors_is_error() {
    let r = parse("let and = 1;", QZ);
    assert_eq!(r.diagnostics[0].level(), Level::Error);
}

#[test]
fn R10202_directive_unknown__refuse() {
    // a qualifier that names no language
    refuse("#[gallena.keep]\nfn f() { }", QZ, "R10202", 1, 3);
}

#[test]
fn R10202_an_unregistered_bare_directive__refuse() {
    // neither the core table nor the language's (lithos 3.2.2, N14-L262)
    refuse("#[bogus]\nfn f() { }", QZ, "R10202", 1, 3);
    refuse("#[trace]\nfn f() { }", QZ, "R10202", 1, 3);
    // galena's `retime` is bare only in a galena file
    refuse("#[retime]\nfn f() { }", QZ, "R10202", 1, 3);
}

#[test]
fn R10202_directive_unknown__accept() {
    accept(
        "#[allow(fit_unpinned, because: \"bench\", expires: \"2027-01-01\")]\nfn f() { }",
        QZ,
    );
    // per-language directives: bare in their own language, qualified elsewhere
    accept("#[place(retained)]\nfn f() { }", QZ);
    accept("#[galena.keep]\nfn f() { }", QZ);
}

#[test]
fn R10203_directive_target_invalid__refuse() {
    // `#![profile]` selects the profile of a file or module, never an item
    refuse("#[profile(bringup)]\nfn f() { }", QZ, "R10203", 1, 3);
    // `#[test]` is on functions and blocks
    refuse("#[test]\nregion r { base: 1 }", QZ, "R10203", 1, 3);
    // an outer directive with no item after it
    refuse(
        "fn f() { }\n#[allow(x, because: \"b\", expires: \"e\")]\n",
        QZ,
        "R10203",
        2,
        3,
    );
    // a directive of items written on the enclosing scope
    refuse(
        "#![deprecated(because: \"x\", replace_with: g)]\nfn f() { }",
        QZ,
        "R10203",
        1,
        4,
    );
}

#[test]
fn R10203_directive_target_invalid__accept() {
    accept("#![profile(bringup)]\nfn f() { }", QZ);
    accept("#[test]\nfn f() { }", QZ);
    accept("#[when(variant: lab)]\nfn f() { }", QZ);
    accept(
        "#[deprecated(because: \"x\", replace_with: g)]\nfn f() { }",
        QZ,
    );
}

fn first<'a>(entries: &'a [AstEntry], head: &str) -> &'a AstEntry {
    entries
        .iter()
        .find(|e| e.head.as_deref() == Some(head))
        .unwrap_or_else(|| panic!("no `{head}` entry"))
}

#[test]
fn lower_items_names_bodies_and_spans() {
    let src = "board t rev a {\n    derating: none;\n    part a: fx_out;\n}\n";
    let p = parse(src, CUP);
    let (ast, diags) = lower(src, &p.cst, CUP, KeywordTable::builtin());
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(ast.entries.len(), 1);
    let b = first(&ast.entries, "board");
    assert_eq!(b.kind, EntryKind::Item);
    assert_eq!(b.name.as_deref(), Some("t"));
    assert_eq!(b.span.text(src), src.trim_end());
    let body = b.body.as_ref().expect("a body");
    assert_eq!(body.kind, Some(BodyKind::Statements));
    assert_eq!(body.entries.len(), 2);
    assert_eq!(body.entries[0].key.as_deref(), Some("derating"));
    assert_eq!(body.entries[0].terminator, Some(';'));
    let part = first(&body.entries, "part");
    assert_eq!(part.name.as_deref(), Some("a"));
}

#[test]
fn lower_directives_waivers_and_docs() {
    let src = "//! the scope doc\n#![profile(bringup)]\n/// blinks\n#[allow(fit_unpinned, because: \"bench only\", expires: \"2027-01-01\")]\nfn f() { }\n";
    let p = parse(src, QZ);
    assert!(p.diagnostics.is_empty(), "{:?}", p.diagnostics);
    let (ast, _) = lower(src, &p.cst, QZ, KeywordTable::builtin());
    assert_eq!(ast.docs, vec!["the scope doc".to_owned()]);
    assert_eq!(ast.directives.len(), 1);
    assert_eq!(ast.directives[0].name, "profile");
    assert!(ast.directives[0].inner);
    let f = first(&ast.entries, "fn");
    assert_eq!(f.docs, vec!["blinks".to_owned()]);
    assert_eq!(f.directives.len(), 1);
    let w = f.directives[0].waiver.as_ref().expect("a waiver");
    assert_eq!(w.slug, "fit_unpinned");
    assert_eq!(w.because.as_deref(), Some("bench only"));
    assert_eq!(w.expires.as_deref(), Some("2027-01-01"));
    assert_eq!(w.site, f.span);
    assert_eq!(f.body.as_ref().map(|b| b.kind), Some(Some(BodyKind::Code)));
}

#[test]
fn lower_use_headers() {
    let src =
        "use cuprite:esc_a@r1.board_netlist as board;\nuse galena:foc.regmap as regs over link;\n";
    let p = parse(src, QZ);
    let (ast, _) = lower(src, &p.cst, QZ, KeywordTable::builtin());
    let u = ast.entries[0].use_header.as_ref().expect("a use header");
    assert_eq!(
        (
            u.product.as_str(),
            u.subject.as_str(),
            u.rev.as_deref(),
            u.path.clone(),
            u.alias.as_deref()
        ),
        (
            "cuprite",
            "esc_a",
            Some("r1"),
            vec!["board_netlist".to_owned()],
            Some("board")
        )
    );
    let u = ast.entries[1].use_header.as_ref().expect("a use header");
    assert_eq!((u.subject.as_str(), u.rev.as_deref()), ("foc", None));
    assert_eq!(u.alias.as_deref(), Some("regs"));
}
