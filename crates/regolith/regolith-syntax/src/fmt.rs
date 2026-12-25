//! `lithos fmt` (lithos 3.2 canonical layout, 10.1 `lithos fmt`): a function of the CST alone.
//!
//! Applied: LF line ends; no trailing whitespace (comments included); four-space indent by
//! bracket depth (openers on one line count once; a line led by closers drops their levels);
//! one space where trivia separated two tokens on a line (no hand alignment); at most one
//! blank line, none at the file start, exactly one LF at the end; one blank line before a
//! top-level item; upper-case hex digits; decimals of five or more integer digits grouped by
//! three (fewer: no `_` in the integer part); the `;` after a `}` that closes a declaration
//! body dropped (U-D67). Never two tokens glued that trivia separated, so the token stream is
//! unchanged but for those canonical forms.
//!
//! Not applied yet (each needs the body grammar or the type): trailing commas of multi-line
//! record bodies, redundant parentheses, simple-unit brackets, prefix for exponent, `source`
//! without parentheses, `require` clause order, the retired-spelling fix-its of 3.A.

use std::collections::BTreeSet;

use crate::cst::{Element, EntryKind, Node, NodeKind};
use crate::keywords::{KeywordTable, Product};
use crate::lexer::{Token, TokenKind};

const OPENERS: &[&str] = &["{", "(", "[", "#(", "#[", "#!["];
const CLOSERS: &[&str] = &["}", ")", "]"];

/// Format `src` (a source file of `product`) to the canonical layout. `fmt(fmt(b)) == fmt(b)`.
pub fn fmt(src: &str, product: Option<Product>) -> String {
    let parsed = crate::parser::parse_generic(src, product, KeywordTable::builtin());
    let cst = &parsed.cst;
    let mut drop = BTreeSet::new();
    collect_drops(src, cst, &mut drop);
    let blank_gaps = top_level_gaps(cst);
    let toks = cst.tokens();
    collapse_same_state(src, &toks, &mut drop);
    let mut force = BTreeSet::new();
    canon_state_brackets(src, &toks, &mut drop, &mut force);
    Writer::new(src, &toks, &drop, &force, &blank_gaps).run()
}

/// The `;` (by start offset) after a `}` that ends an item entry, at any depth.
fn collect_drops(src: &str, node: &Node, out: &mut BTreeSet<u32>) {
    if node.kind == NodeKind::Entry(EntryKind::Item) {
        let sig: Vec<&Element> = node
            .children
            .iter()
            .filter(|c| !matches!(c, Element::Token(t) if t.kind.is_trivia()))
            .collect();
        if let [.., Element::Node(b), Element::Token(t)] = sig.as_slice()
            && b.kind == NodeKind::Block
            && t.kind == TokenKind::Punct
            && t.text(src) == ";"
        {
            out.insert(t.span.start);
        }
    }
    for n in node.nodes() {
        collect_drops(src, n, out);
    }
}

/// `T[S -> S]` is `T[S]` (R2-13): the arrow, the second state and the space around them go when
/// both names are the same one state, nothing but spaces stands inside and no exit follows. A
/// set (`[A | B -> A | B]`) is left as written.
fn collapse_same_state(src: &str, toks: &[Token], drop: &mut BTreeSet<u32>) {
    let text = |t: &Token| t.text(src);
    for (i, open) in toks.iter().enumerate() {
        let tight = i > 0
            && toks[i - 1].span.end == open.span.start
            && (toks[i - 1].kind == TokenKind::Word
                || text(&toks[i - 1]) == ">"
                || is_revision(src, toks, i - 1));
        if !(tight && open.kind == TokenKind::Punct && text(open) == "[") {
            continue;
        }
        // the tokens inside up to `]`, spaces allowed, anything else but the pattern refuses
        let mut k = i + 1;
        let mut seen: Vec<usize> = Vec::new();
        let mut spaces: Vec<usize> = Vec::new();
        while let Some(t) = toks.get(k) {
            if t.kind == TokenKind::Whitespace {
                spaces.push(k);
            } else {
                seen.push(k);
                if text(t) == "]" || seen.len() > 4 {
                    break;
                }
            }
            k += 1;
        }
        if let [a, arrow, b, close] = seen[..]
            && toks[a].kind == TokenKind::Word
            && toks[b].kind == TokenKind::Word
            && text(&toks[arrow]) == "->"
            && text(&toks[close]) == "]"
            && text(&toks[a]) == text(&toks[b])
            && text(&toks[a]).starts_with(|c: char| c.is_ascii_uppercase())
        {
            for &d in spaces.iter().chain(&[arrow, b]) {
                drop.insert(toks[d].span.start);
            }
            // keep the space-free `[S]`: the whitespace before `S` goes too
        }
    }
}

/// The canonical spacing of a state bracket (R2-02): nothing inside the brackets or before a
/// comma, one space on each side of `->` and `|`, one after a comma and after `on`. A bracket
/// that holds a comment, a line break or anything but states, `->`, `|`, `,` and `on` is left
/// as written. The tokens that must have a space before them go into `force`.
fn canon_state_brackets(
    src: &str,
    toks: &[Token],
    drop: &mut BTreeSet<u32>,
    force: &mut BTreeSet<u32>,
) {
    let text = |t: &Token| t.text(src);
    for (i, open) in toks.iter().enumerate() {
        let tight = i > 0
            && toks[i - 1].span.end == open.span.start
            && (toks[i - 1].kind == TokenKind::Word
                || text(&toks[i - 1]) == ">"
                || is_revision(src, toks, i - 1));
        if !(tight && open.kind == TokenKind::Punct && text(open) == "[") {
            continue;
        }
        let mut spaces: Vec<usize> = Vec::new();
        let mut sig: Vec<usize> = Vec::new();
        let mut closed = false;
        for (k, t) in toks.iter().enumerate().skip(i + 1) {
            match t.kind {
                TokenKind::Whitespace => spaces.push(k),
                TokenKind::Word => sig.push(k),
                TokenKind::Punct if ["->", "|", ","].contains(&t.text(src)) => sig.push(k),
                TokenKind::Punct if text(t) == "]" => {
                    closed = true;
                    break;
                }
                _ => break,
            }
        }
        let Some(&first) = sig.first() else { continue };
        let head = text(&toks[first]);
        if !closed || !(head == "_" || head.starts_with(|c: char| c.is_ascii_uppercase())) {
            continue;
        }
        for &d in &spaces {
            drop.insert(toks[d].span.start);
        }
        for &k in sig.iter().skip(1) {
            if text(&toks[k]) != "," && !drop.contains(&toks[k].span.start) {
                force.insert(toks[k].span.start);
            }
        }
    }
}

/// True when `toks[k]` is the revision number of `Dev@2` (R2-05): a number glued to an `@`
/// that is glued to a name.
fn is_revision(src: &str, toks: &[Token], k: usize) -> bool {
    k >= 2
        && toks[k].kind == TokenKind::Number
        && toks[k - 1].span.end == toks[k].span.start
        && toks[k - 1].text(src) == "@"
        && toks[k - 2].kind == TokenKind::Word
        && toks[k - 2].span.end == toks[k - 1].span.start
}

/// `(end of an entry, start of the next top-level attribute or item)`: a blank line goes
/// between them when they sit on different lines.
fn top_level_gaps(cst: &Node) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut prev: Option<&Node> = None;
    for n in cst.nodes() {
        let starts_item = matches!(n.kind, NodeKind::Attr | NodeKind::Entry(EntryKind::Item));
        if let Some(p) = prev
            && matches!(p.kind, NodeKind::Entry(_))
            && starts_item
        {
            out.push((p.span.end, n.span.start));
        }
        prev = Some(n);
    }
    out
}

/// The canonical text of a number token: integer-part digit groups.
fn canon_number(text: &str) -> String {
    let int_len = text
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'_')
        .count();
    let digits: String = text[..int_len].chars().filter(|c| *c != '_').collect();
    let mut int = String::new();
    if digits.len() >= 5 {
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                int.push('_');
            }
            int.push(c);
        }
    } else {
        int = digits;
    }
    int + &text[int_len..]
}

fn canon_token(t: Token, src: &str) -> String {
    let text = t.text(src);
    match t.kind {
        TokenKind::Hex if text.len() >= 2 => {
            format!("{}{}", &text[..2], text[2..].to_ascii_uppercase())
        }
        TokenKind::Number => canon_number(text),
        TokenKind::Comment | TokenKind::DocComment | TokenKind::InnerDocComment => {
            text.trim_end_matches([' ', '\t', '\r']).to_owned()
        }
        _ => text.to_owned(),
    }
}

struct Writer<'a> {
    src: &'a str,
    toks: &'a [Token],
    drop: &'a BTreeSet<u32>,
    force: &'a BTreeSet<u32>,
    gaps: &'a [(u32, u32)],
    gap: usize,
    out: String,
    /// The line id of each open bracket.
    stack: Vec<usize>,
    line: usize,
    at_line_start: bool,
    pending_space: bool,
}

impl<'a> Writer<'a> {
    fn new(
        src: &'a str,
        toks: &'a [Token],
        drop: &'a BTreeSet<u32>,
        force: &'a BTreeSet<u32>,
        gaps: &'a [(u32, u32)],
    ) -> Self {
        Self {
            src,
            toks,
            drop,
            force,
            gaps,
            gap: 0,
            out: String::new(),
            stack: Vec::new(),
            line: 0,
            at_line_start: true,
            pending_space: false,
        }
    }

    fn text(&self, i: usize) -> &'a str {
        self.toks[i].text(self.src)
    }

    fn is_punct(&self, i: usize, set: &[&str]) -> bool {
        self.toks[i].kind == TokenKind::Punct && set.contains(&self.text(i))
    }

    /// Indent depth of the line whose first token is `i`.
    fn depth_at(&self, i: usize) -> usize {
        let mut closers = 0;
        let mut k = i;
        while k < self.toks.len() {
            let t = self.toks[k];
            if t.kind == TokenKind::Whitespace {
                k += 1;
                continue;
            }
            if self.is_punct(k, CLOSERS) && !self.drop.contains(&t.span.start) {
                closers += 1;
                k += 1;
                continue;
            }
            break;
        }
        let open = &self.stack[..self.stack.len().saturating_sub(closers)];
        let mut depth = 0;
        let mut last = None;
        for &l in open {
            if last != Some(l) {
                depth += 1;
                last = Some(l);
            }
        }
        depth
    }

    /// Before a visible token at `start`: the blank line a top-level item wants.
    fn gap_before(&mut self, start: u32) {
        while let Some(&(end, next)) = self.gaps.get(self.gap) {
            if start < end {
                return;
            }
            if self.at_line_start {
                if !self.out.is_empty() && !self.out.ends_with("\n\n") {
                    self.out.push('\n');
                }
                self.gap += 1;
                return;
            }
            if start >= next {
                // the item starts on the entry's line: no blank line
                self.gap += 1;
                continue;
            }
            return;
        }
    }

    fn run(mut self) -> String {
        for i in 0..self.toks.len() {
            let t = self.toks[i];
            match t.kind {
                TokenKind::Whitespace if self.drop.contains(&t.span.start) => {}
                TokenKind::Whitespace => {
                    if !self.at_line_start {
                        self.pending_space = true;
                    }
                }
                TokenKind::Newline => {
                    self.line += 1;
                    self.pending_space = false;
                    if self.out.is_empty() || self.out.ends_with("\n\n") {
                        continue;
                    }
                    self.out.push('\n');
                    self.at_line_start = true;
                }
                _ => {
                    if self.drop.contains(&t.span.start) {
                        continue;
                    }
                    self.gap_before(t.span.start);
                    if self.at_line_start {
                        let depth = self.depth_at(i);
                        for _ in 0..depth {
                            self.out.push_str("    ");
                        }
                    } else if self.pending_space || self.force.contains(&t.span.start) {
                        self.out.push(' ');
                    }
                    self.out.push_str(&canon_token(t, self.src));
                    if self.is_punct(i, CLOSERS) {
                        self.stack.pop();
                    } else if self.is_punct(i, OPENERS) {
                        self.stack.push(self.line);
                    }
                    self.at_line_start = false;
                    self.pending_space = false;
                }
            }
        }
        while self.out.ends_with('\n') {
            self.out.pop();
        }
        if !self.out.is_empty() {
            self.out.push('\n');
        }
        self.out
    }
}
