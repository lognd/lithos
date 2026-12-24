//! Stage-1 checks over the generic CST: expressions ([`crate::expr`]), the refusal productions
//! of grammar.ebnf.md (`peg` block part 7, Refusals) that the generic parse can see, and the token checks of the CST
//! checks list (units, name case, dot numbers).
//!
//! Each check fires only on a shape the accepting grammar refuses, so a file the PEG accepts
//! gives no finding here; where a check needs more of the PEG than the generic parse has (the
//! entry tails, CST checks 1, 3, 5 and 13), it is not run (see the crate docs).

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use regolith_units::UnitTable;

use crate::cst::{Delim, Node, NodeKind};
use crate::diag::Diagnostic;
use crate::expr::{Item, check_items, items};
use crate::keywords::{KeywordTable, Position, Product};
use crate::lexer::{KW, Token, TokenKind};
use crate::pos::Span;
use crate::states;

/// Control and expression terminals of the PEG (decision N14-L226).
const CONTROL: &[&str] = &[
    "if", "match", "for", "while", "loop", "return", "break", "continue", "select", "derived",
];

const SI_PREFIXES: &[&str] = &[
    "y", "z", "a", "f", "p", "n", "u", "m", "k", "M", "G", "T", "P", "Ki", "Mi", "Gi", "Ti",
];

struct Ctx<'a> {
    src: &'a str,
    product: Option<Product>,
    table: &'a KeywordTable,
    out: Vec<Diagnostic>,
}

/// Run every stage-1 check on `cst`, appending findings to `out`.
pub(crate) fn run(
    src: &str,
    cst: &Node,
    product: Option<Product>,
    table: &KeywordTable,
    out: &mut Vec<Diagnostic>,
) {
    let mut cx = Ctx {
        src,
        product,
        table,
        out: Vec::new(),
    };
    cx.walk(cst);
    let toks = cst.tokens();
    cx.tokens(&toks);
    cx.noncanonical(&toks);
    out.append(&mut cx.out);
}

impl Ctx<'_> {
    fn diag(&mut self, code: &'static str, span: Span, msg: impl Into<String>) {
        self.out.push(Diagnostic::new(code, span, msg));
    }

    fn walk(&mut self, node: &Node) {
        match node.kind {
            NodeKind::File | NodeKind::Block => {
                for c in node.nodes() {
                    if matches!(c.kind, NodeKind::Entry(_)) {
                        self.entry_start(c);
                        self.second_equals(c);
                    }
                    self.walk(c);
                }
            }
            NodeKind::Entry(_) | NodeKind::Group(_) | NodeKind::Attr | NodeKind::InnerAttr => {
                let mut its = items(node);
                if !matches!(node.kind, NodeKind::Entry(_)) && !its.is_empty() {
                    // drop the brackets of a group or attribute
                    its.remove(0);
                    if its
                        .last()
                        .and_then(|i| i.tok())
                        .is_some_and(|t| matches!(t.text(self.src), ")" | "]"))
                    {
                        its.pop();
                    }
                }
                if node.kind == NodeKind::Group(Delim::Elab) && its.is_empty() {
                    let open = node.tokens()[0];
                    self.diag(
                        "R10209",
                        open.span,
                        "an empty elaboration list: a module with no parameter writes no `#( )`",
                    );
                }
                let exprs: Vec<Item<'_>> = its
                    .iter()
                    .copied()
                    .filter(|i| !matches!(i, Item::Node(n) if matches!(n.kind, NodeKind::Attr | NodeKind::InnerAttr)))
                    .collect();
                if !(node.kind == NodeKind::Group(Delim::Bracket) && self.unit_bracket(node)) {
                    check_items(
                        self.src,
                        &exprs,
                        !matches!(node.kind, NodeKind::Entry(_)),
                        self.product,
                        self.table,
                        &mut self.out,
                    );
                }
                self.siblings(node, &exprs);
                self.type_shapes(node, &exprs);
                for c in node.nodes() {
                    self.walk(c);
                }
            }
        }
    }

    /// Type position shapes (grammar `type`, `type_prim`, `opt_prim`). Stage 1 has no type
    /// parser, so this reads the token run after a marker: a `:` after a word anywhere (the `?`
    /// rules only), and, strictly, the first `:` of a `let` or `const` entry, each `:` in the
    /// parameter list of a `fn` entry and the `->` after it.
    fn type_shapes(&mut self, node: &Node, its: &[Item<'_>]) {
        let is_entry = matches!(node.kind, NodeKind::Entry(_));
        let head = |k: usize| -> Option<&str> {
            its.get(k)
                .and_then(|i| i.tok())
                .filter(|t| t.kind == TokenKind::Word)
                .map(|t| t.text(self.src))
        };
        let lead = [head(0), head(1)];
        let is_decl = is_entry && lead.iter().flatten().any(|w| matches!(*w, "let" | "const"));
        let is_fn = is_entry && lead.iter().flatten().any(|w| *w == "fn");
        let mut first_colon = true;
        for (k, it) in its.iter().enumerate() {
            let Some(t) = it.tok() else { continue };
            if t.kind != TokenKind::Punct {
                continue;
            }
            let text = t.text(self.src);
            let after_word = k > 0 && its[k - 1].tok().is_some_and(|p| p.kind == TokenKind::Word);
            if text == ":" && after_word {
                self.type_chain(its, k + 1, is_decl && first_colon);
                first_colon = false;
            } else if text == "->"
                && is_fn
                && matches!(its.get(k.wrapping_sub(1)), Some(Item::Node(g)) if g.kind == NodeKind::Group(Delim::Paren))
            {
                self.type_chain(its, k + 1, true);
            }
        }
        if is_fn
            && let Some(Item::Node(g)) = its
                .iter()
                .find(|i| matches!(i, Item::Node(g) if g.kind == NodeKind::Group(Delim::Paren)))
        {
            let mut inner = items(g);
            inner.remove(0);
            if inner
                .last()
                .and_then(|i| i.tok())
                .is_some_and(|t| t.text(self.src) == ")")
            {
                inner.pop();
            }
            // the name colon of each parameter: the first `:` at angle depth 0 after a `,`
            let (mut depth, mut want) = (0i32, true);
            for (k, it) in inner.iter().enumerate() {
                match it.tok().map(|t| t.text(self.src)) {
                    Some("<") if k > 0 && inner[k - 1].span().end == it.span().start => depth += 1,
                    Some(">") if depth > 0 => depth -= 1,
                    Some(">>") if depth > 0 => depth = (depth - 2).max(0),
                    Some(",") if depth == 0 => want = true,
                    Some(":") if depth == 0 && want => {
                        want = false;
                        let after_word = k > 0
                            && inner[k - 1]
                                .tok()
                                .is_some_and(|p| p.kind == TokenKind::Word);
                        if after_word {
                            self.type_chain(&inner, k + 1, true);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// The prefix constructors of one type, from `its[start]`: `?`, `&`, `&mut`, `[..]`. The
    /// operand (a word or a group) ends the run unread.
    fn type_chain(&mut self, its: &[Item<'_>], start: usize, strict: bool) {
        let mut q_ok = true;
        let mut pending: Option<Span> = None;
        let mut k = start;
        while let Some(it) = its.get(k) {
            match it {
                Item::Node(n) if n.kind == NodeKind::Group(Delim::Bracket) => {
                    q_ok = true;
                    pending = Some(n.span);
                    let glued = its
                        .get(k + 1)
                        .and_then(|i| i.tok())
                        .is_some_and(|t| t.text(self.src) == "<" && t.span.start == n.span.end);
                    if glued {
                        return;
                    }
                }
                Item::Node(n) if n.kind == NodeKind::Block => break,
                Item::Node(_) => return,
                Item::Tok(t) => {
                    let text = t.text(self.src);
                    match (t.kind, text) {
                        (TokenKind::Punct, "?") => {
                            if !q_ok {
                                self.once(
                                    "R10201",
                                    t.span,
                                    "a second `?` in a type; one `?` may follow `[]`, `[N]`, `&` or `&mut`",
                                );
                                return;
                            }
                            q_ok = false;
                            pending = Some(t.span);
                        }
                        (TokenKind::Punct, "&") => {
                            q_ok = true;
                            pending = Some(t.span);
                            let is_mut = its.get(k + 1).and_then(|i| i.tok()).is_some_and(|m| {
                                m.kind == TokenKind::Word && m.text(self.src) == "mut"
                            });
                            if is_mut {
                                k += 1;
                            }
                        }
                        (TokenKind::Punct, "=" | "," | ";" | ")" | "]" | "}") => break,
                        (TokenKind::Word, _) => {
                            if strict {
                                self.type_tail(its, k);
                            }
                            return;
                        }
                        _ if strict => {
                            self.once("R10201", t.span, format!("`{text}` cannot start a type"));
                            return;
                        }
                        _ => return,
                    }
                }
            }
            k += 1;
        }
        if let Some(span) = pending {
            let text = span.text(self.src);
            let bracket = text.starts_with('[');
            if !bracket || strict {
                self.once("R10201", span, format!("no type after `{text}`"));
            }
        }
    }

    /// What follows the path of a type in a strict position: a revision, type arguments and a
    /// state bracket (rule X9, CST check 16). `its[k]` is the first word of the path.
    #[allow(clippy::many_single_char_names)]
    fn type_tail(&mut self, its: &[Item<'_>], k: usize) {
        let src = self.src;
        let text = |i: usize| its.get(i).and_then(|x| x.tok()).map(|t| t.text(src));
        let glued = |i: usize| i > 0 && its[i - 1].span().end == its[i].span().start;
        let is_word = |i: usize| {
            its.get(i)
                .and_then(|x| x.tok())
                .is_some_and(|t| t.kind == TokenKind::Word)
        };
        let mut j = k + 1;
        while text(j) == Some(".") && glued(j) && is_word(j + 1) && glued(j + 1) {
            j += 2;
        }
        if text(j) == Some("@") {
            let num = its
                .get(j + 1)
                .and_then(|x| x.tok())
                .filter(|t| t.kind == TokenKind::Number && glued(j + 1));
            let Some(num) = num else { return };
            if glued(j) {
                j += 2;
            } else {
                if states::is_revision_state(num.text(src)) && text(j + 2) != Some("..") {
                    self.once(
                        "R10201",
                        its[j].span(),
                        "a revision is written tight, `Dev@2[Open]`; with a space the bracket is a unit",
                    );
                }
                return;
            }
        }
        if text(j) == Some("<") && glued(j) {
            let mut depth = 0i32;
            let mut end = None;
            for (m, it) in its.iter().enumerate().skip(j) {
                match it.tok().map(|t| t.text(src)) {
                    Some("<") => depth += 1,
                    Some(">") => depth -= 1,
                    Some(">>") => depth -= 2,
                    Some("->") => {
                        self.once(
                            "R10201",
                            it.span(),
                            "a state is written in `[..]` after the type, never inside `<..>`",
                        );
                        return;
                    }
                    Some(";" | "{" | "}" | "=") => return,
                    _ => {}
                }
                if depth <= 0 {
                    end = Some(m);
                    break;
                }
            }
            let Some(end) = end else { return };
            j = end + 1;
        }
        let Some(Item::Node(g)) = its.get(j) else {
            return;
        };
        if g.kind != NodeKind::Group(Delim::Bracket) {
            return;
        }
        let open = Span::new(g.span.start, g.span.start + 1);
        let mut inner = items(g);
        inner.remove(0);
        let close = match inner.last() {
            Some(Item::Tok(t)) if t.text(src) == "]" => {
                let c = t.span;
                inner.pop();
                c
            }
            _ => return,
        };
        if !glued(j) {
            // `secret [16]u8`: a qualifier before an array type is no state bracket
            if states::is_candidate(src, &inner) {
                self.once(
                    "R10201",
                    open,
                    "a state bracket is written tight after its type",
                );
            } else if states::is_state_set(src, &inner)
                && its.get(j + 1).is_none_or(|n| {
                    n.tok().is_some_and(|t| {
                        matches!(t.text(src), "=" | "," | ";" | ")" | "]" | "}" | "{")
                    })
                })
            {
                // no element type follows, so the bracket cannot be an array type's length
                self.once(
                    "R10201",
                    open,
                    "a state bracket is written tight after its type",
                );
            }
        } else if inner.is_empty() {
            self.once("R10201", open, "a state bracket holds at least one state");
        } else if states::is_candidate(src, &inner)
            && let Err((span, msg)) = states::check(src, &inner, close)
        {
            self.once("R10201", span, msg);
        } else if text(j + 1) == Some("<") && glued(j + 1) {
            self.once(
                "R10201",
                its[j + 1].span(),
                "type arguments come before the state bracket",
            );
        }
    }

    /// `diag`, unless the same finding is already recorded.
    fn once(&mut self, code: &'static str, span: Span, msg: impl Into<String>) {
        if !self.out.iter().any(|d| d.code == code && d.span == span) {
            self.diag(code, span, msg);
        }
    }

    /// A `[unit_expr]` group: words, digits and `* / ^ ( ) -` with no trivia inside.
    fn unit_bracket(&self, n: &Node) -> bool {
        let toks = n.tokens();
        toks.iter().all(|t| {
            !t.kind.is_trivia()
                && match t.kind {
                    TokenKind::Word | TokenKind::Number => true,
                    TokenKind::Punct => {
                        matches!(
                            t.text(self.src),
                            "[" | "]" | "(" | ")" | "*" | "/" | "^" | "-" | "%"
                        )
                    }
                    _ => false,
                }
        }) && toks.iter().any(|t| t.kind == TokenKind::Word)
    }

    /// True when item `prev` lets a following `( )` be a call or a parameter list.
    fn callable(&self, prev: Option<Item<'_>>) -> bool {
        match prev {
            None => false,
            Some(Item::Node(n)) => matches!(n.kind, NodeKind::Group(_)),
            Some(Item::Tok(t)) => match t.kind {
                TokenKind::Word => {
                    let w = t.text(self.src);
                    !KW.contains(&w) && !CONTROL.contains(&w) && w != "not"
                }
                TokenKind::Punct => matches!(t.text(self.src), ")" | "]" | ">"),
                TokenKind::String => true,
                _ => false,
            },
        }
    }

    /// Checks between siblings: `R10208 unit_type_parens`, `R10210
    /// argument_positional_after_named`.
    fn siblings(&mut self, node: &Node, its: &[Item<'_>]) {
        let params = self.params_index(node, its);
        for (k, it) in its.iter().enumerate() {
            let Item::Node(g) = it else { continue };
            if g.kind != NodeKind::Group(Delim::Paren) {
                continue;
            }
            let inner = items(g);
            let open = g.tokens()[0];
            let prev = k.checked_sub(1).map(|p| its[p]);
            let callable = self.callable(prev);
            if inner.len() <= 2
                && inner
                    .last()
                    .and_then(|i| i.tok())
                    .is_some_and(|t| t.text(self.src) == ")")
            {
                if !callable {
                    self.diag(
                        "R10208",
                        open.span,
                        "`()` is never a type or a value; write `void`",
                    );
                }
                continue;
            }
            if callable && Some(k) != params {
                self.arg_order(open, &inner[1..]);
            }
        }
    }

    /// The parameter list of an item or statement entry: its first `( )` before any `=`, `:`,
    /// `->` or block.
    fn params_index(&self, node: &Node, its: &[Item<'_>]) -> Option<usize> {
        if !matches!(
            node.kind,
            NodeKind::Entry(crate::cst::EntryKind::Item | crate::cst::EntryKind::Lead)
        ) {
            return None;
        }
        for (k, it) in its.iter().enumerate() {
            match it {
                Item::Node(n) if n.kind == NodeKind::Group(Delim::Paren) => return Some(k),
                Item::Node(n) if n.kind == NodeKind::Block => return None,
                Item::Tok(t) if matches!(t.text(self.src), "=" | ":" | "->") => return None,
                _ => {}
            }
        }
        None
    }

    /// `refuse_arg_order`: a positional argument or spread after a named one.
    fn arg_order(&mut self, open: Token, inner: &[Item<'_>]) {
        let mut named = false;
        // split at the top-level commas; a comma inside type arguments `<..>` is not one
        let mut args: Vec<&[Item<'_>]> = Vec::new();
        let (mut from, mut depth) = (0usize, 0i32);
        for (k, it) in inner.iter().enumerate() {
            let t = it.tok().map(|t| t.text(self.src));
            match t {
                Some("<") if k > 0 && inner[k - 1].span().end == it.span().start => depth += 1,
                Some(">") if depth > 0 => depth -= 1,
                Some(">>") if depth > 0 => depth = (depth - 2).max(0),
                Some("," | ")") if depth == 0 => {
                    args.push(&inner[from..k]);
                    from = k + 1;
                }
                _ => {}
            }
        }
        args.push(&inner[from.min(inner.len())..]);
        for arg in args {
            let Some(first) = arg.first() else { continue };
            let is_named = first.tok().is_some_and(|t| {
                t.kind == TokenKind::Word
                    && !(PRODUCTS.contains(&t.text(self.src))
                        && arg.get(1).is_some_and(|c| c.span().start == t.span.end))
            }) && arg
                .get(1)
                .and_then(|i| i.tok())
                .is_some_and(|t| t.text(self.src) == ":");
            if is_named {
                named = true;
            } else if named {
                self.diag(
                    "R10210",
                    open.span,
                    format!(
                        "a positional argument `{}` after a named one; write positional arguments first",
                        first.span().text(self.src)
                    ),
                );
                return;
            }
        }
    }

    /// `tail` of the PEG allows exactly one `=` before the entry's `;` (a brace between two of
    /// them starts the `{ .. } = value ;` form, which has its own single `=`): a second `=` at the
    /// top level of one entry is `R10201 syntax_unexpected` at that `=`.
    fn second_equals(&mut self, entry: &Node) {
        // an error token already refused this entry; its tail is not read past it
        if items(entry).iter().any(|i| {
            i.tok().is_some_and(|t| {
                matches!(
                    t.kind,
                    TokenKind::Error | TokenKind::BadNumber | TokenKind::Unknown
                )
            })
        }) {
            return;
        }
        let mut seen = false;
        let mut prev: [&str; 2] = ["", ""];
        for it in items(entry) {
            let cur = match it {
                Item::Tok(t) => t.text(self.src),
                Item::Node(_) => "",
            };
            let pin = prev == ["#", "fit"]; // `locator#fit=N` is a pin, not a tail
            prev = [prev[1], cur];
            match it {
                Item::Tok(_) if pin && cur == "=" => {}
                Item::Node(n) if matches!(n.kind, NodeKind::Block) => seen = false,
                Item::Tok(t) if t.text(self.src) == ";" => return,
                Item::Tok(t) if t.text(self.src) == "=" => {
                    if seen {
                        self.diag(
                            "R10201",
                            t.span,
                            "a second `=` in one item: the tail takes exactly one `= value`",
                        );
                        return;
                    }
                    seen = true;
                }
                _ => {}
            }
        }
    }

    /// The refusal productions tried at an entry start: `refuse_reserved` (R10102),
    /// `refuse_foreign` (R10204) and `refuse_head` (R10212 or R10201).
    fn entry_start(&mut self, entry: &Node) {
        let its: Vec<Item<'_>> = items(entry)
            .into_iter()
            .filter(|i| !matches!(i, Item::Node(n) if matches!(n.kind, NodeKind::Attr | NodeKind::InnerAttr)))
            .collect();
        let (Some(Item::Tok(t0)), Some(Item::Tok(t1))) =
            (its.first().copied(), its.get(1).copied())
        else {
            return;
        };
        if t0.kind != TokenKind::Word {
            return;
        }
        let gap = &self.src[t0.span.end as usize..t1.span.start as usize];
        if gap.is_empty() || !gap.bytes().all(|b| b == b' ' || b == b'\t') {
            return;
        }
        let w0 = t0.text(self.src);
        let w1 = t1.text(self.src);
        let has = |w: &str, pos| self.product.is_some_and(|p| self.table.has(p, w, pos));
        let head = has(w0, Position::Head) || matches!(w0, "let" | "const");
        // refuse_reserved: `<HEAD> KW`
        if head && t1.kind == TokenKind::Word && KW.contains(&w1) {
            let expr_start = matches!(w1, "not" | "true" | "false" | "none" | "auto" | "try");
            let nameless = self.product.is_some_and(|p| self.table.is_nameless(p, w0));
            if !(expr_start && nameless) {
                self.diag(
                    "R10102",
                    t1.span,
                    format!("`{w1}` is reserved and is never a name: a reserved word in a name position; rename it"),
                );
            }
            return;
        }
        let Some(p) = self.product else { return };
        let any_table = |w: &str| {
            [
                Position::Head,
                Position::Lead,
                Position::Clause,
                Position::Qualifier,
            ]
            .into_iter()
            .any(|pos| has(w, pos))
                || self.table.is_head2_first(p, w)
        };
        let name_or_string =
            (t1.kind == TokenKind::Word && !KW.contains(&w1) && !CONTROL.contains(&w1))
                || t1.kind == TokenKind::String;
        // a clause word tight before `.` is a path root, not a clause (`<CLAUSE> !^"."`)
        let path_root = its
            .get(2)
            .and_then(|i| i.tok())
            .is_some_and(|t| t.text(self.src) == "." && t.span.start == t1.span.end);
        let clause = has(w1, Position::Clause) && !path_root;
        if !name_or_string || clause || KW.contains(&w0) || CONTROL.contains(&w0) {
            return;
        }
        if any_table(w0) {
            return;
        }
        // refuse_foreign: another product's head at item start
        if self.table.is_foreign_head(p, w0) {
            self.diag(
                "R10204",
                t0.span,
                format!(
                    "`{w0}` is an item head of another product, not of {}",
                    p.name()
                ),
            );
            return;
        }
        // refuse_head: `NAME NAME` at an entry start, where no head matches
        if t1.kind != TokenKind::Word
            || matches!(
                w0,
                "always" | "never" | "eventually" | "next" | "await" | "try"
            )
        {
            return;
        }
        let near = self.table.near_misses(p, w0, Position::Head);
        if near.is_empty() {
            self.diag(
                "R10201",
                t0.span,
                format!("`{w0}` is not an item head of {}", p.name()),
            );
        } else {
            let list = match near.as_slice() {
                [a] => format!("`{a}`"),
                [a, b] => format!("`{a}` or `{b}`"),
                [a, b, c, ..] => format!("`{a}`, `{b}` or `{c}`"),
                [] => String::new(),
            };
            self.diag(
                "R10212",
                t0.span,
                format!("`{w0}` is not an item head; did you mean {list}?"),
            );
        }
    }

    /// `R10107 line_end_or_tab_noncanonical`: the first CR before LF or TAB outside strings
    /// (comments included), once per file (3.2, Encoding).
    fn noncanonical(&mut self, toks: &[Token]) {
        let hit = toks.iter().find_map(|t| {
            let scan = matches!(
                t.kind,
                TokenKind::Whitespace
                    | TokenKind::Newline
                    | TokenKind::Comment
                    | TokenKind::DocComment
                    | TokenKind::InnerDocComment
            );
            if !scan {
                return None;
            }
            let k = t.text(self.src).find(['\t', '\r'])?;
            let at = t.span.start + u32::try_from(k).expect("short");
            Some((
                Span::new(at, at + 1),
                self.src.as_bytes()[at as usize] == b'\t',
            ))
        });
        if let Some((span, tab)) = hit {
            let what = if tab { "a TAB" } else { "a CR before LF" };
            self.diag(
                "R10107",
                span,
                format!("{what} outside strings: the canonical layout is LF and four spaces; run `lithos fmt`"),
            );
        }
    }

    /// Token checks: `R10106` leading underscore, `R10101` dot number, `R10104`, `R10103`,
    /// `R10105`.
    fn tokens(&mut self, toks: &[Token]) {
        let sig: Vec<Token> = toks
            .iter()
            .copied()
            .filter(|t| !t.kind.is_trivia())
            .collect();
        let aliases = self.unit_aliases(&sig);
        let mut seen_units: HashMap<String, Span> = HashMap::new();
        for (k, t) in sig.iter().enumerate() {
            let text = t.text(self.src);
            match t.kind {
                TokenKind::Word => {
                    let b = text.as_bytes();
                    let lead = b.iter().take_while(|c| **c == b'_').count();
                    if lead > 0 && b.get(lead).is_some_and(u8::is_ascii_alphanumeric) {
                        self.diag(
                            "R10106",
                            t.span,
                            format!("`{text}`: a name never starts with `_`; rename it"),
                        );
                    }
                }
                TokenKind::Punct if text == "." => {
                    let Some(n) = sig.get(k + 1) else { continue };
                    let prev_operand =
                        k.checked_sub(1)
                            .map(|p| sig[p])
                            .is_some_and(|p| match p.kind {
                                TokenKind::Punct => {
                                    matches!(p.text(self.src), ")" | "]" | "}" | ">")
                                }
                                TokenKind::Word => !KW.contains(&p.text(self.src)),
                                _ => true,
                            });
                    let nt = n.text(self.src);
                    let digits = nt.bytes().take_while(u8::is_ascii_digit).count();
                    if !prev_operand
                        && n.kind == TokenKind::Word
                        && n.span.start == t.span.end
                        && digits > 0
                        && nt[digits..].bytes().all(|c| c.is_ascii_alphabetic())
                    {
                        self.diag(
                            "R10101",
                            t.span,
                            format!(
                                "`.{nt}`: a decimal needs a digit before the point; write `0.{nt}`"
                            ),
                        );
                    }
                }
                TokenKind::Number => self.number(&sig, k, &aliases, &mut seen_units),
                _ => {}
            }
        }
    }

    /// `R10104`, `R10103` and `R10105` on the decimal literal `sig[k]`.
    fn number(
        &mut self,
        sig: &[Token],
        k: usize,
        aliases: &HashSet<String>,
        seen_units: &mut HashMap<String, Span>,
    ) {
        let t = sig[k];
        let text = t.text(self.src);
        let Some(u) = unit_start(text) else { return };
        let unit = &text[u..];
        let ustart = t.span.start + u32::try_from(u).expect("short");
        let next = sig.get(k + 1).filter(|n| n.span.start == t.span.end);
        let after = sig
            .get(k + 2)
            .filter(|a| next.is_some_and(|n| a.span.start == n.span.end));
        let compound = !unit.starts_with('[')
            && next.is_some_and(|n| match n.text(self.src) {
                "^" => true,
                "/" => after.is_some_and(|a| a.kind == TokenKind::Word || a.text(self.src) == "("),
                _ => false,
            });
        if compound {
            self.diag(
                "R10104",
                Span::new(ustart, t.span.end),
                format!(
                    "a compound unit as a bare suffix; write it in brackets: `{}[{unit}{}{}]`",
                    &text[..u],
                    next.map_or("", |n| n.text(self.src)),
                    after.map_or("", |a| a.text(self.src)),
                ),
            );
            return;
        }
        if !unit.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return;
        }
        let stem = unit.trim_end_matches(|c: char| c.is_ascii_digit());
        if SI_PREFIXES.contains(&stem)
            && !aliases.contains(unit)
            && units().is_none_or(|tb| tb.parse_unit(unit).is_err())
        {
            self.diag(
                    "R10103",
                    t.span,
                    format!("`{text}`: `{stem}` is a prefix with no unit; write the unit (`{}{stem}ohm`, `{}{stem}F`)", &text[..u], &text[..u]),
                );
            return;
        }
        // N14-M215: the same number and unit symbol, the prefix differing only in case
        if unit.len() >= 2 {
            let key = format!("{}{}", &text[..u], unit.to_ascii_lowercase());
            if let Some(prev) = seen_units.get(&key)
                && prev.text(self.src) != unit
                && prev.text(self.src)[1..] == unit[1..]
            {
                let prev_t = prev.text(self.src).to_owned();
                self.diag(
                    "R10105",
                    t.span,
                    format!(
                        "`{text}` and a literal in `{prev_t}` differ only in the case of a prefix"
                    ),
                );
            } else {
                seen_units
                    .entry(key)
                    .or_insert(Span::new(ustart, t.span.end));
            }
        }
    }

    /// Words declared by `unit <word>` in this file (module unit aliases).
    fn unit_aliases(&self, sig: &[Token]) -> HashSet<String> {
        sig.windows(2)
            .filter(|w| w[0].text(self.src) == "unit" && w[1].kind == TokenKind::Word)
            .map(|w| w[1].text(self.src).to_owned())
            .collect()
    }
}

const PRODUCTS: &[&str] = &["quartzite", "galena", "cuprite", "hematite", "fluorite"];

fn units() -> Option<&'static UnitTable> {
    static T: OnceLock<Option<UnitTable>> = OnceLock::new();
    T.get_or_init(|| UnitTable::core().ok()).as_ref()
}

/// The byte offset of the unit part of a decimal literal token (`3.3V` -> 3), if any.
fn unit_start(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    if b.len() > 1 && b[0] == b'0' && matches!(b[1], b'x' | b'b') {
        return None;
    }
    let mut i = 0;
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
            i += 1;
        }
    }
    if i < b.len() && matches!(b[i], b'e' | b'E') {
        let mut k = i + 1;
        if k < b.len() && matches!(b[k], b'+' | b'-') {
            k += 1;
        }
        if b.get(k).is_some_and(u8::is_ascii_digit) {
            i = k;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    (i < b.len()).then_some(i)
}
