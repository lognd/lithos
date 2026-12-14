//! The generic entry/block parser of the shared grammar (grammar.ebnf.md `file`, `entry`,
//! `brace`, `attr`, `inner_attr`, `sep`).
//!
//! An entry is the token trees up to its separator: `;` or `,` (consumed), a `}` that closes
//! the enclosing block, or EOF. A `{ }` block ends the entry unless a separator or a
//! continuation follows it (`else`, `orelse`, `at`, `source`, `assumed`, `with`, `and`, `or`,
//! `implies`, `until`, a binary operator, or a `.` glued to the `}`). Brackets are balanced
//! groups; a `{ }` inside a group is a block. Every token, trivia included, is kept.

use crate::cst::{Delim, Element, EntryKind, Node, NodeKind};
use crate::diag::Diagnostic;
use crate::keywords::{KeywordTable, Position, Product};
use crate::lexer::{Token, TokenKind, lex};
use crate::pos::Span;

/// The result of a parse: the lossless CST and the stage-1 diagnostics in source order.
#[derive(Debug, Clone)]
pub struct Parse {
    /// The `File` node.
    pub cst: Node,
    /// Findings, sorted by start offset.
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse `src`, classifying entries with the built-in keyword table for `product`.
pub fn parse(src: &str, product: Option<Product>) -> Parse {
    parse_with(src, product, KeywordTable::builtin())
}

/// Parse `src` with an explicit keyword table: the generic entry/block parse, then the stage-1
/// CST checks (expressions, refusal productions, token checks) and those of
/// AST lowering ([`crate::lower`]: rule T, directives).
pub fn parse_with(src: &str, product: Option<Product>, table: &KeywordTable) -> Parse {
    let mut p = parse_generic(src, product, table);
    crate::check::run(src, &p.cst, product, table, &mut p.diagnostics);
    let (_, mut lowered) = crate::ast::lower(src, &p.cst, product, table);
    p.diagnostics.append(&mut lowered);
    p.diagnostics.sort_by_key(|d| d.span.start);
    p
}

/// The generic entry/block parse alone (lexical and bracket diagnostics only).
pub(crate) fn parse_generic(src: &str, product: Option<Product>, table: &KeywordTable) -> Parse {
    let mut p = Parser {
        src,
        toks: lex(src),
        pos: 0,
        diags: Vec::new(),
        product,
        table,
    };
    let cst = p.file();
    let mut diagnostics = p.diags;
    diagnostics.sort_by_key(|d| d.span.start);
    Parse { cst, diagnostics }
}

/// Words that continue an entry after a closing `}`.
const CONTINUE_WORDS: &[&str] = &[
    "else", "orelse", "at", "source", "assumed", "with", "and", "or", "implies", "until",
];

/// Binary operators (grammar.ebnf.md `binop`, `assign_op`) that continue an entry after `}`.
const CONTINUE_PUNCTS: &[&str] = &[
    "->", "<->", "=>", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "&", "|", "^",
    "<<", ">>", "++", "|>", "!>", "+|", "-|", "*|", "+%", "-%", "+!", "-!", "*!", "/_", "/^", "/~",
    "/!", "/|", ".*", "./", "..", "..=", "+/-", "=", ":=", "+=", "-=", "*=", "+|=", "-|=", "*|=",
    "+%=", "-%=",
];

/// `head_stop` after a head word: the word is a name or key, not a head.
const HEAD_STOPS: &[&str] = &["=", ".", "(", "[", ",", ";", ":"];

const CONTROL_WORDS: &[&str] = &[
    "if", "for", "forall", "while", "loop", "match", "within", "after",
];

struct Parser<'a> {
    src: &'a str,
    toks: Vec<Token>,
    pos: usize,
    diags: Vec<Diagnostic>,
    product: Option<Product>,
    table: &'a KeywordTable,
}

fn node(kind: NodeKind, children: Vec<Element>) -> Node {
    let span = match (children.first(), children.last()) {
        (Some(a), Some(b)) => Span::new(a.span().start, b.span().end),
        _ => Span::default(),
    };
    Node {
        kind,
        span,
        children,
    }
}

impl Parser<'_> {
    /// Index of the next non-trivia token at or after `self.pos`.
    fn next_sig(&self) -> Option<usize> {
        (self.pos..self.toks.len()).find(|&i| !self.toks[i].kind.is_trivia())
    }

    fn peek(&self) -> Option<Token> {
        self.next_sig().map(|i| self.toks[i])
    }

    fn peek_text(&self) -> Option<&str> {
        self.peek().map(|t| t.text(self.src))
    }

    fn trivia(&mut self, out: &mut Vec<Element>) {
        while self.pos < self.toks.len() && self.toks[self.pos].kind.is_trivia() {
            out.push(Element::Token(self.toks[self.pos]));
            self.pos += 1;
        }
    }

    /// Push the trivia and the next significant token; diagnose error tokens.
    fn bump(&mut self, out: &mut Vec<Element>) -> Token {
        self.trivia(out);
        let t = self.toks[self.pos];
        self.pos += 1;
        match t.kind {
            TokenKind::Error => {
                let text = t.text(self.src);
                let msg = if text.starts_with('"') {
                    "string refused: unclosed on its line, an escape outside the list, or a brace outside an interpolation".to_owned()
                } else {
                    outside_table(text)
                };
                self.diags.push(Diagnostic::lexical_invalid(t.span, msg));
            }
            TokenKind::BadNumber => self.diags.push(Diagnostic::lexical_invalid(
                t.span,
                "a leading zero before another digit",
            )),
            TokenKind::Unknown => self.diags.push(Diagnostic::syntax_unexpected(
                t.span,
                format!("`{}` starts no token", t.text(self.src)),
            )),
            _ => {}
        }
        out.push(Element::Token(t));
        t
    }

    fn file(&mut self) -> Node {
        let mut children = Vec::new();
        self.entries(&mut children, None);
        self.trivia(&mut children);
        node(NodeKind::File, children)
    }

    /// Entries until `closer` (not consumed) or EOF; stray closers are diagnosed and kept.
    fn entries(&mut self, out: &mut Vec<Element>, closer: Option<&str>) {
        loop {
            let Some(text) = self.peek_text() else { return };
            if Some(text) == closer {
                return;
            }
            match text {
                "}" | ")" | "]" => {
                    let t = self.bump(out);
                    let msg = format!("`{}` closes nothing", t.text(self.src));
                    self.diags.push(Diagnostic::syntax_unexpected(t.span, msg));
                }
                "#![" => {
                    self.trivia(out);
                    let n = self.attr(NodeKind::InnerAttr);
                    out.push(Element::Node(n));
                }
                _ => {
                    self.trivia(out);
                    let n = self.entry();
                    out.push(Element::Node(n));
                }
            }
        }
    }

    fn attr(&mut self, kind: NodeKind) -> Node {
        let mut c = Vec::new();
        let open = self.bump(&mut c);
        self.group_body(&mut c, open, "]");
        node(kind, c)
    }

    fn entry(&mut self) -> Node {
        let mut c = Vec::new();
        let mut first = true;
        // token index of the `>` closing type arguments: a `,` before it does not end the entry
        let mut angle_end: Option<usize> = None;
        while let Some(t) = self.peek() {
            let text = t.text(self.src);
            let idx = self.next_sig().unwrap_or(self.pos);
            if text == "<" && angle_end.is_none_or(|e| idx > e) {
                angle_end = self.type_args_end(idx);
            }
            match text {
                "," if angle_end.is_some_and(|e| idx < e) => {
                    self.bump(&mut c);
                }
                ";" | "," => {
                    self.bump(&mut c);
                    break;
                }
                "}" | ")" | "]" => {
                    if first {
                        // only reachable when an entry starts at a closer that is not ours
                        self.bump(&mut c);
                        let msg = format!("`{text}` closes nothing");
                        self.diags.push(Diagnostic::syntax_unexpected(t.span, msg));
                    }
                    break;
                }
                "{" => {
                    self.trivia(&mut c);
                    let b = self.block();
                    c.push(Element::Node(b));
                    let end = self.toks[self.pos - 1].span.end;
                    match self.peek() {
                        Some(n) if matches!(n.text(self.src), ";" | ",") => {
                            self.bump(&mut c);
                            break;
                        }
                        Some(n) if self.continues(n, end) => {}
                        _ => break,
                    }
                }
                "(" | "[" | "#(" => {
                    self.trivia(&mut c);
                    let g = self.group();
                    c.push(Element::Node(g));
                }
                "#[" => {
                    self.trivia(&mut c);
                    let a = self.attr(NodeKind::Attr);
                    c.push(Element::Node(a));
                }
                "#![" => {
                    self.trivia(&mut c);
                    let a = self.attr(NodeKind::InnerAttr);
                    c.push(Element::Node(a));
                }
                _ => {
                    self.bump(&mut c);
                }
            }
            first = false;
        }
        let kind = self.classify(&c);
        node(NodeKind::Entry(kind), c)
    }

    /// The token index of the `>` that closes type arguments opened by the `<` at `open`, when
    /// that `<` is tight after a word (rule X3) and the brackets balance before a `;`, `=`, `{`
    /// or `}`.
    fn type_args_end(&self, open: usize) -> Option<usize> {
        let prev = self.toks.get(open.checked_sub(1)?)?;
        if prev.kind != TokenKind::Word {
            return None;
        }
        let mut depth: i32 = 0;
        let mut nest: i32 = 0;
        for k in open..self.toks.len() {
            let t = self.toks[k];
            match t.text(self.src) {
                "(" | "[" => nest += 1,
                ")" | "]" => nest -= 1,
                "<" if nest == 0 => depth += 1,
                ">" if nest == 0 => depth -= 1,
                ">>" if nest == 0 => depth -= 2,
                ";" | "=" | "{" | "}" => return None,
                _ => {}
            }
            if nest < 0 || depth < 0 {
                return None;
            }
            if depth == 0 {
                return Some(k);
            }
        }
        None
    }

    /// True when token `n` continues an entry after a `}` that ends at byte `end`.
    fn continues(&self, n: Token, end: u32) -> bool {
        let text = n.text(self.src);
        match n.kind {
            TokenKind::Word => CONTINUE_WORDS.contains(&text),
            TokenKind::Punct => {
                (text == "." && n.span.start == end) || CONTINUE_PUNCTS.contains(&text)
            }
            _ => false,
        }
    }

    fn block(&mut self) -> Node {
        let mut c = Vec::new();
        let open = self.bump(&mut c);
        self.entries(&mut c, Some("}"));
        if self.peek_text() == Some("}") {
            self.bump(&mut c);
        } else {
            self.diags.push(Diagnostic::syntax_unexpected(
                open.span,
                "`{` is never closed",
            ));
        }
        node(NodeKind::Block, c)
    }

    fn group(&mut self) -> Node {
        let mut c = Vec::new();
        let open = self.bump(&mut c);
        let (delim, close) = match open.text(self.src) {
            "(" => (Delim::Paren, ")"),
            "#(" => (Delim::Elab, ")"),
            _ => (Delim::Bracket, "]"),
        };
        self.group_body(&mut c, open, close);
        node(NodeKind::Group(delim), c)
    }

    /// Token trees up to `close`. A `;` or a `}` ends an unclosed group (not consumed); the
    /// other closer is diagnosed and taken as this group's closer.
    fn group_body(&mut self, c: &mut Vec<Element>, open: Token, close: &str) {
        loop {
            let Some(t) = self.peek() else {
                self.unclosed(open);
                return;
            };
            match t.text(self.src) {
                x if x == close => {
                    self.bump(c);
                    return;
                }
                ")" | "]" => {
                    self.bump(c);
                    let msg = format!("expected `{close}` to close the `{}`", open.text(self.src));
                    self.diags.push(Diagnostic::syntax_unexpected(t.span, msg));
                    return;
                }
                ";" | "}" => {
                    self.unclosed(open);
                    return;
                }
                "{" => {
                    self.trivia(c);
                    let b = self.block();
                    c.push(Element::Node(b));
                }
                "(" | "[" | "#(" => {
                    self.trivia(c);
                    let g = self.group();
                    c.push(Element::Node(g));
                }
                "#[" => {
                    self.trivia(c);
                    let a = self.attr(NodeKind::Attr);
                    c.push(Element::Node(a));
                }
                _ => {
                    self.bump(c);
                }
            }
        }
    }

    fn unclosed(&mut self, open: Token) {
        let msg = format!("`{}` is never closed", open.text(self.src));
        self.diags
            .push(Diagnostic::syntax_unexpected(open.span, msg));
    }

    /// The entry class from its first significant tokens after its attributes.
    fn classify(&self, c: &[Element]) -> EntryKind {
        let sig: Vec<Token> = c
            .iter()
            .filter_map(|e| match e {
                Element::Token(t) if !t.kind.is_trivia() => Some(*t),
                Element::Node(n) if matches!(n.kind, NodeKind::Attr | NodeKind::InnerAttr) => None,
                Element::Node(n) => n.tokens().into_iter().find(|t| !t.kind.is_trivia()),
                Element::Token(_) => None,
            })
            .collect();
        let word = |i: usize| {
            sig.get(i)
                .filter(|t| t.kind == TokenKind::Word)
                .map(|t| t.text(self.src))
        };
        let text = |i: usize| sig.get(i).map(|t| t.text(self.src));
        let Some(w0) = word(0) else {
            return EntryKind::Other;
        };
        if w0 == "use" {
            return EntryKind::Use;
        }
        if CONTROL_WORDS.contains(&w0) && !matches!(text(1), Some(":" | "=" | "." | ";" | ",")) {
            return EntryKind::Control;
        }
        let Some(p) = self.product else {
            return EntryKind::Other;
        };
        if let Some(w1) = word(1)
            && self.table.has(p, &format!("{w0} {w1}"), Position::Head2)
        {
            return EntryKind::Item;
        }
        let stop = text(1).is_none_or(|t| HEAD_STOPS.contains(&t) || CONTINUE_PUNCTS.contains(&t));
        if self.table.has(p, w0, Position::Head) && !stop {
            return EntryKind::Item;
        }
        if self.table.has(p, w0, Position::Lead) && text(1) != Some(".") {
            return EntryKind::Lead;
        }
        EntryKind::Other
    }
}

/// The message of a character outside the lexical table (lithos 3.2): it names the character by
/// its code point, since a CR or a BOM is invisible in an editor (finding W4 of ~04Y1TJR).
fn outside_table(text: &str) -> String {
    let Some(c) = text.chars().next() else {
        return "byte outside the lexical table".to_owned();
    };
    let what = match c {
        '\r' => " (a CR not followed by LF; save the file with LF or CRLF line ends)",
        '\u{feff}' => " (a byte order mark; save the file as UTF-8 without one)",
        _ => "",
    };
    format!(
        "`U+{:04X}` is outside the lexical table{what}",
        u32::from(c)
    )
}
