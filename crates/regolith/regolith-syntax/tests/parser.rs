//! Generic entry/block parser contract (grammar.ebnf.md `file`, `entry`, `brace`, `sep`).

use regolith_syntax::{Delim, EntryKind, LineIndex, Node, NodeKind, Product, parse};

fn entry_kinds(n: &Node) -> Vec<EntryKind> {
    n.entries()
        .map(|e| match e.kind {
            NodeKind::Entry(k) => k,
            _ => unreachable!(),
        })
        .collect()
}

fn first_block(n: &Node) -> &Node {
    fn find(n: &Node) -> Option<&Node> {
        for c in n.nodes() {
            if c.kind == NodeKind::Block {
                return Some(c);
            }
            if let Some(b) = find(c) {
                return Some(b);
            }
        }
        None
    }
    find(n).expect("a block")
}

fn clean(src: &str, p: Option<Product>) -> Node {
    let r = parse(src, p);
    assert!(r.diagnostics.is_empty(), "{src}: {:?}", r.diagnostics);
    assert_eq!(r.cst.print(src), src);
    r.cst
}

#[test]
fn print_of_parse_is_identity() {
    let src = "//! doc\n#![profile(bringup)]\nuse std.units;\n\n/// f\n#[test]\npure fn f(a: u8) -> u8 { a + 1 }\n";
    let cst = clean(src, Some(Product::Quartzite));
    assert_eq!(cst.kind, NodeKind::File);
    assert_eq!(
        cst.nodes()
            .filter(|n| n.kind == NodeKind::InnerAttr)
            .count(),
        1
    );
    assert_eq!(entry_kinds(&cst), [EntryKind::Use, EntryKind::Item]);
}

#[test]
fn entries_end_at_separator_or_closing_brace() {
    let src =
        "task blink(led: Pin[Output]) { state on: bool = false; on = not on; led.set(on); }\nlet x = 1;";
    let cst = clean(src, Some(Product::Quartzite));
    assert_eq!(entry_kinds(&cst).len(), 2);
    assert_eq!(first_block(&cst).entries().count(), 3);
}

#[test]
fn record_body_with_nested_block_and_optional_last_comma() {
    let src = "runtime { a: 1, b: { c: 2 }, d: 3 }";
    let cst = clean(src, Some(Product::Cuprite));
    assert_eq!(first_block(&cst).entries().count(), 3);
}

#[test]
fn continuation_words_after_a_block() {
    let src = "fn f() { if a { x(); } else if b { y(); } else { z(); } let v = match q { .a => 1, _ => { 2 } }; commit { s = 1; } at tick; }";
    let cst = clean(src, Some(Product::Quartzite));
    let body = first_block(&cst);
    let kinds = entry_kinds(body);
    assert_eq!(
        kinds,
        [EntryKind::Control, EntryKind::Item, EntryKind::Other]
    ); // `let` is a kernel head
}

#[test]
fn groups_are_balanced_and_hold_blocks() {
    let src = "inst u = m#(w: 8)(clk: c, cfg: .{ a: 1 });";
    let cst = clean(src, Some(Product::Galena));
    let entry = cst.entries().next().unwrap();
    let delims: Vec<_> = entry
        .nodes()
        .filter_map(|n| match n.kind {
            NodeKind::Group(d) => Some(d),
            _ => None,
        })
        .collect();
    assert_eq!(delims, [Delim::Elab, Delim::Paren]);
}

#[test]
fn head_word_used_as_key_is_not_an_item() {
    let cst = clean(
        "board b rev a { state: 1; derating: none; }",
        Some(Product::Cuprite),
    );
    assert_eq!(entry_kinds(&cst), [EntryKind::Item]);
}

#[test]
fn unclosed_brace_is_syntax_unexpected_with_position() {
    let src = "fn f() {\n    let x = 1;\n";
    let r = parse(src, Some(Product::Quartzite));
    assert_eq!(r.cst.print(src), src);
    assert_eq!(r.diagnostics.len(), 1);
    let d = &r.diagnostics[0];
    assert_eq!((d.code, d.slug), ("R10201", "syntax_unexpected"));
    let ix = LineIndex::new(src);
    assert_eq!(ix.line_col(d.span.start).to_string(), "1:8");
    assert!(d.render(&ix).starts_with("1:8: R10201 syntax_unexpected"));
}

#[test]
fn stray_and_mismatched_closers() {
    let src = "let a = (1];\n}\n";
    let r = parse(src, None);
    assert_eq!(r.cst.print(src), src);
    let ix = LineIndex::new(src);
    let at: Vec<String> = r
        .diagnostics
        .iter()
        .map(|d| format!("{} {}", ix.line_col(d.span.start), d.code))
        .collect();
    assert_eq!(at, ["1:11 R10201", "2:1 R10201"]);
}

#[test]
fn error_tokens_are_lexical_invalid() {
    let src = "let a = 1;\nlet s = \"open\nlet b = 007;\nlet c = x ' y;\n";
    let r = parse(src, None);
    assert_eq!(r.cst.print(src), src);
    let ix = LineIndex::new(src);
    let at: Vec<String> = r
        .diagnostics
        .iter()
        .map(|d| format!("{} {} {}", ix.line_col(d.span.start), d.code, d.slug))
        .collect();
    assert_eq!(
        at,
        [
            "2:9 R10101 lexical_invalid",
            "3:9 R10101 lexical_invalid",
            "4:11 R10201 syntax_unexpected"
        ]
    );
}

#[test]
fn resumes_after_a_diagnostic() {
    let src = "let a = (1;\nlet b = 2;\n";
    let r = parse(src, None);
    assert_eq!(r.cst.print(src), src);
    assert!(!r.diagnostics.is_empty());
    assert_eq!(r.cst.entries().count(), 2, "{:#?}", r.cst);
}

#[test]
fn keyword_tables_and_products() {
    use regolith_syntax::{KeywordTable, Position, Span};
    let t = KeywordTable::builtin();
    assert!(!t.is_empty() && t.len() > 500);
    assert_eq!(Product::from_extension("qzp"), Some(Product::Quartzite));
    assert_eq!(Product::from_extension("cupp"), Some(Product::Cuprite));
    assert_eq!(Product::from_extension("rs"), None);
    assert!(t.has(Product::Quartzite, "pure fn", Position::Head2));
    assert!(t.is_foreign_head(Product::Quartzite, "board"));
    assert!(!t.is_foreign_head(Product::Cuprite, "board"));
    let small = KeywordTable::from_tsv("h\nkernel\tlet\tK\thead\ncuprite\tnet\tR\thead\n");
    assert_eq!(small.len(), 2);
    assert_eq!(Span::new(2, 5).len(), 3);
    assert!(Span::new(4, 4).is_empty());
}
