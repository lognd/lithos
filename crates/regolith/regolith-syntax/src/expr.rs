//! Expressions and precedence (grammar.ebnf.md, the `peg` block part 4, rule X7) over the token trees of one
//! entry or bracket group.
//!
//! A precedence-climbing parser reads the longest expression that starts at an item and stops at
//! the first item that cannot continue it (a separator, a clause word, a block, an arrow). The
//! entry grammar around it (clauses, keys, tails) is not parsed here: a stop is never an error,
//! so the parser only diagnoses operator sequences the grammar refuses:
//!
//! - `R10205 precedence_undefined_between_groups`: `and` beside `or` (at the first operator of
//!   the other kind), `implies` or `until` chained or mixed (at the second), a bitwise chain as
//!   the left operand of a comparison (at the chain's first character; `refuse_bitmix`);
//! - `R10206 comparison_chained`: a comparison operand of a comparison, at the second operator;
//! - `R10201 syntax_unexpected`: any other bitwise mix (`a | b & c`, `a + b & c`, `c == a & b`),
//!   at the operator the PEG stops before;
//! - `R10207 operator_whitespace_asymmetric` (CST check 12): trivia on one side of a binary
//!   operator only.

use crate::cst::{Element, Node, NodeKind};
use crate::diag::Diagnostic;
use crate::keywords::{KeywordTable, Position, Product};
use crate::lexer::{Token, TokenKind};
use crate::pos::Span;

/// A significant item of a node: a token or a nested node.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Item<'a> {
    Tok(Token),
    Node(&'a Node),
}

impl Item<'_> {
    pub(crate) fn span(self) -> Span {
        match self {
            Self::Tok(t) => t.span,
            Self::Node(n) => n.span,
        }
    }

    pub(crate) fn tok(self) -> Option<Token> {
        match self {
            Self::Tok(t) => Some(t),
            Self::Node(_) => None,
        }
    }
}

/// The items of an entry without its attributes: what an entry's grammar reads.
pub(crate) fn entry_items(entry: &Node) -> Vec<Item<'_>> {
    items(entry)
        .into_iter()
        .filter(|i| !matches!(i, Item::Node(n) if matches!(n.kind, NodeKind::Attr | NodeKind::InnerAttr)))
        .collect()
}

/// The significant children of `node` (trivia dropped; attributes kept as nodes).
pub(crate) fn items(node: &Node) -> Vec<Item<'_>> {
    node.children
        .iter()
        .filter_map(|c| match c {
            Element::Token(t) if t.kind.is_trivia() => None,
            Element::Token(t) => Some(Item::Tok(*t)),
            Element::Node(n) => Some(Item::Node(n)),
        })
        .collect()
}

/// The operator groups of rule X7.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpGroup {
    /// `orelse`, `catch`.
    Orelse,
    /// `within` (deadline or containment).
    Within,
    /// `|>`, `!>`.
    Pipe,
    /// `implies`, `until`.
    Implication,
    /// `and`.
    And,
    /// `or`.
    Or,
    /// `== != <= >= < > in before after conforms matches`.
    Relational,
    /// `+/-`, `~`, `@`.
    Band,
    /// `..`, `..=`.
    Range,
    /// `++`.
    Concat,
    /// `+ - +| -| +% -% +! -!`.
    Additive,
    /// `* / % /_ /^ /~ /! /| *| *! .* ./`.
    Multiplicative,
    /// `& | ^ << >>`.
    Bitwise,
}

impl OpGroup {
    /// Left binding power: larger binds tighter.
    pub(crate) const fn bp(self) -> u8 {
        match self {
            Self::Orelse => 1,
            Self::Within => 2,
            Self::Pipe => 3,
            Self::Implication => 4,
            Self::And | Self::Or => 5,
            Self::Relational => 6,
            Self::Band => 7,
            Self::Range => 8,
            Self::Concat => 9,
            Self::Additive => 10,
            Self::Multiplicative => 11,
            Self::Bitwise => 12,
        }
    }
}

const UNARY_BP: u8 = 13;
const POSTFIX_BP: u8 = 14;

/// An expression tree over source spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// A primary with its postfix operators (`f(x).y[i]`), a literal, or a bracket group.
    Atom(Span),
    /// A prefix operator (`-`, `not`, `~`, `&`, `try`, `always`, `..`) and its operand.
    Prefix(Span, Box<Expr>),
    /// A binary operator: its group, its token span, and the operands.
    Binary(OpGroup, Span, Box<Expr>, Box<Expr>),
    /// `|params| body`.
    Lambda(Span, Box<Expr>),
}

impl Expr {
    /// The bytes the expression covers.
    pub fn span(&self) -> Span {
        match self {
            Self::Atom(s) => *s,
            Self::Prefix(s, e) | Self::Lambda(s, e) => Span::new(s.start, e.span().end),
            Self::Binary(_, _, l, r) => Span::new(l.span().start, r.span().end),
        }
    }

    /// An S-expression of the tree: atoms and operators by their source text.
    pub fn sexpr(&self, src: &str) -> String {
        match self {
            Self::Atom(s) => s.text(src).to_owned(),
            Self::Prefix(s, e) | Self::Lambda(s, e) => {
                format!("({} {})", s.text(src), e.sexpr(src))
            }
            Self::Binary(_, op, l, r) => {
                format!("({} {} {})", op.text(src), l.sexpr(src), r.sexpr(src))
            }
        }
    }
}

const RELOP_PUNCTS: &[&str] = &["==", "!=", "<=", ">=", "<", ">"];
const ADD_PUNCTS: &[&str] = &["+", "-", "+|", "-|", "+%", "-%", "+!", "-!"];
const MUL_PUNCTS: &[&str] = &[
    "*", "/", "%", "/_", "/^", "/~", "/!", "/|", "*|", "*!", ".*", "./",
];
const BIT_PUNCTS: &[&str] = &["&", "|", "^", "<<", ">>"];
/// Words that are never a primary (grammar.ebnf.md `KW` less the literal words).
const NOT_OPERAND: &[&str] = &[
    "and", "or", "in", "before", "after", "implies", "use", "let", "const", "orelse", "catch",
    "else", "within",
];
const TEMPORAL: &[&str] = &["always", "never", "eventually", "next"];
/// Control, jump and binding words: a word after one of them is its operand, not a juxtaposed atom.
const CONTROL_WORDS: &[&str] = &[
    "if", "match", "for", "forall", "while", "loop", "return", "break", "continue", "select",
    "derived", "mut", "as", "yield", "do",
];

pub(crate) struct ExprParser<'a, 'b> {
    pub(crate) src: &'a str,
    pub(crate) items: &'b [Item<'a>],
    pub(crate) pos: usize,
    pub(crate) diags: Vec<Diagnostic>,
    pub(crate) product: Option<Product>,
    pub(crate) table: &'a KeywordTable,
}

impl<'a> ExprParser<'a, '_> {
    fn text(&self, i: usize) -> Option<&'a str> {
        match self.items.get(i)? {
            Item::Tok(t) => Some(t.text(self.src)),
            Item::Node(_) => None,
        }
    }

    fn kind(&self, i: usize) -> Option<TokenKind> {
        self.items.get(i)?.tok().map(|t| t.kind)
    }

    fn is_word(&self, i: usize, w: &str) -> bool {
        self.kind(i) == Some(TokenKind::Word) && self.text(i) == Some(w)
    }

    fn is_punct(&self, i: usize, p: &str) -> bool {
        self.kind(i) == Some(TokenKind::Punct) && self.text(i) == Some(p)
    }

    /// True when item `i` starts right where item `i - 1` ends.
    fn glued_before(&self, i: usize) -> bool {
        i > 0
            && self
                .items
                .get(i)
                .is_some_and(|it| it.span().start == self.items[i - 1].span().end)
    }

    fn glued_after(&self, i: usize) -> bool {
        self.glued_before(i + 1)
    }

    fn span(&self, i: usize) -> Span {
        self.items[i].span()
    }

    /// Whether item `i` can start an operand.
    fn starts_operand(&self, i: usize) -> bool {
        let Some(it) = self.items.get(i) else {
            return false;
        };
        match it {
            Item::Node(n) => matches!(n.kind, NodeKind::Group(_)),
            Item::Tok(t) => match t.kind {
                TokenKind::Word => !NOT_OPERAND.contains(&t.text(self.src)),
                TokenKind::Number
                | TokenKind::Hex
                | TokenKind::Bin
                | TokenKind::Code
                | TokenKind::Date
                | TokenKind::String => true,
                TokenKind::Punct => match t.text(self.src) {
                    "-" | "~" | "&" | "?" | ".." | "..=" | "$" | "|" | "+/-" => true,
                    "+" => self.glued_after(i),
                    "." => self.kind(i + 1) == Some(TokenKind::Word) && self.glued_after(i),
                    _ => false,
                },
                _ => false,
            },
        }
    }

    /// The binary operator at item `i`, if it is one in operator position.
    fn binop(&self, i: usize) -> Option<OpGroup> {
        let t = self.items.get(i)?.tok()?;
        let s = t.text(self.src);
        match t.kind {
            TokenKind::Punct => {
                if RELOP_PUNCTS.contains(&s) {
                    Some(OpGroup::Relational)
                } else if ADD_PUNCTS.contains(&s) {
                    Some(OpGroup::Additive)
                } else if MUL_PUNCTS.contains(&s) {
                    Some(OpGroup::Multiplicative)
                } else if BIT_PUNCTS.contains(&s) {
                    Some(OpGroup::Bitwise)
                } else {
                    match s {
                        "|>" | "!>" => Some(OpGroup::Pipe),
                        "++" => Some(OpGroup::Concat),
                        ".." | "..=" => Some(OpGroup::Range),
                        "+/-" | "~" => Some(OpGroup::Band),
                        _ => None,
                    }
                }
            }
            TokenKind::Word => match s {
                "orelse" | "catch" => Some(OpGroup::Orelse),
                "within" => Some(OpGroup::Within),
                "and" => Some(OpGroup::And),
                "or" => Some(OpGroup::Or),
                "implies" => Some(OpGroup::Implication),
                "until" if self.starts_operand(i + 1) => Some(OpGroup::Implication),
                "in" | "before" | "after" => Some(OpGroup::Relational),
                "conforms" | "matches" if self.starts_operand(i + 1) => Some(OpGroup::Relational),
                _ => None,
            },
            _ => None,
        }
    }

    fn diag(&mut self, code: &'static str, span: Span, msg: impl Into<String>) {
        self.diags.push(Diagnostic::new(code, span, msg));
    }

    /// Parse the longest expression at `self.pos` binding at least `min_bp`.
    pub(crate) fn expr(&mut self, min_bp: u8) -> Option<Expr> {
        let mut lhs = self.prefix()?;
        loop {
            let i = self.pos;
            let Some(g) = self.binop(i) else { break };
            if g.bp() < min_bp {
                break;
            }
            let op = self.handler_span(i, g, &lhs);
            let op_text = op.text(self.src);
            // `count -1`, `facing +z`, `residual |y| ..`: a clause word and its argument (a
            // signed literal, an axis word, a lambda), not a binary operator
            if matches!(op_text, "-" | "+" | "|")
                && !self.glued_before(i)
                && self.glued_after(i)
                && self.lone_clause_word(&lhs)
            {
                break;
            }
            // `return ~a`: a jump word and its prefix `~` operand (grammar `jump`, `unary`)
            if op_text == "~"
                && !self.glued_before(i)
                && self.glued_after(i)
                && matches!(&lhs, Expr::Atom(s) if CONTROL_WORDS.contains(&s.text(self.src)))
            {
                break;
            }
            // a word relational after a complete comparison is the clause `in r`, `after d`
            if g == OpGroup::Relational
                && self.kind(i) == Some(TokenKind::Word)
                && matches!(&lhs, Expr::Binary(OpGroup::Relational, ..))
            {
                break;
            }
            self.pos += 1;
            let rhs = match g {
                OpGroup::Range => {
                    if self.starts_operand(self.pos) {
                        self.expr(OpGroup::Concat.bp())
                    } else {
                        lhs = Expr::Prefix(op, Box::new(lhs));
                        continue;
                    }
                }
                OpGroup::Orelse if matches!(self.items.get(self.pos), Some(Item::Node(n)) if n.kind == NodeKind::Block) =>
                {
                    self.pos += 1;
                    Some(Expr::Atom(self.span(self.pos - 1)))
                }
                OpGroup::Within => self.expr(OpGroup::Range.bp()),
                OpGroup::Band if op_text == "~" => self.expr(POSTFIX_BP),
                OpGroup::Band | OpGroup::Bitwise => self.expr(UNARY_BP),
                _ => self.expr(g.bp() + 1),
            };
            let Some(rhs) = rhs else {
                // an operator with no operand: not ours to diagnose; stop before it
                self.pos = i;
                break;
            };
            self.check_trivia(i, g);
            self.check_mix(g, op, &lhs, &rhs);
            lhs = Expr::Binary(g, op, Box::new(lhs), Box::new(rhs));
        }
        Some(lhs)
    }

    fn lone_clause_word(&self, e: &Expr) -> bool {
        let Expr::Atom(s) = e else { return false };
        let w = s.text(self.src);
        if !w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return false;
        }
        self.product.is_none_or(|p| {
            self.table.has(p, w, Position::Clause) || self.table.has(p, w, Position::Lead)
        })
    }

    /// CST check 12: the same trivia on both sides of a binary operator.
    fn check_trivia(&mut self, i: usize, g: OpGroup) {
        if self.kind(i) != Some(TokenKind::Punct) || g == OpGroup::Range {
            return;
        }
        let (tight_before, tight_after) = (self.glued_before(i), self.glued_after(i));
        if tight_before != tight_after {
            let s = self.span(i);
            let side = if tight_before { "after" } else { "before" };
            self.diag(
                "R10207",
                s,
                format!(
                    "`{}` has trivia {side} it only; write the same trivia on both sides",
                    s.text(self.src)
                ),
            );
        }
    }

    /// The group rules of X7 when `op` joins `l` and `r`.
    fn check_mix(&mut self, g: OpGroup, op: Span, l: &Expr, r: &Expr) {
        let lg = match l {
            Expr::Binary(lg, lop, ..) => Some((*lg, *lop)),
            _ => None,
        };
        let rg = match r {
            Expr::Binary(rg, rop, ..) => Some((*rg, *rop)),
            _ => None,
        };
        let op_text = op.text(self.src);
        if g == OpGroup::Relational {
            if let Some((OpGroup::Bitwise, _)) = lg {
                self.diag(
                    "R10205",
                    l.span(),
                    format!("a bitwise chain beside `{op_text}`: parenthesize the bitwise chain"),
                );
                return;
            }
            if let Some((OpGroup::Relational, _)) = lg {
                self.diag(
                    "R10206",
                    op,
                    format!("comparisons do not chain: `{op_text}` after a comparison; split it with `and`"),
                );
                return;
            }
        }
        if matches!(g, OpGroup::And | OpGroup::Or)
            && let Some((lgg @ (OpGroup::And | OpGroup::Or), lop)) = lg
            && lgg != g
        {
            self.diag(
                "R10205",
                op,
                format!(
                    "`{}` and `{op_text}` never mix without parentheses",
                    lop.text(self.src)
                ),
            );
            return;
        }
        if g == OpGroup::Implication
            && let Some((OpGroup::Implication, lop)) = lg
        {
            self.diag(
                "R10205",
                op,
                format!(
                    "`{}` and `{op_text}` do not chain or mix; parenthesize one side",
                    lop.text(self.src)
                ),
            );
            return;
        }
        // a bitwise chain holds one operator kind and stands beside no arithmetic or comparison
        let loose = matches!(
            g,
            OpGroup::Orelse
                | OpGroup::Within
                | OpGroup::Pipe
                | OpGroup::Implication
                | OpGroup::And
                | OpGroup::Or
        );
        if loose {
            return;
        }
        if g == OpGroup::Bitwise {
            if let Some((OpGroup::Bitwise, lop)) = lg
                && lop.text(self.src) != op_text
            {
                self.diag(
                    "R10201",
                    op,
                    format!(
                        "`{}` and `{op_text}` in one bitwise chain; parenthesize one of them",
                        lop.text(self.src)
                    ),
                );
                return;
            }
            return;
        }
        if let Some((OpGroup::Bitwise, _)) = lg {
            self.diag(
                "R10201",
                op,
                format!("`{op_text}` after a bitwise chain; parenthesize the chain"),
            );
        } else if let Some((OpGroup::Bitwise, rop)) = rg {
            self.diag(
                "R10201",
                rop,
                format!(
                    "a bitwise `{}` beside `{op_text}`; parenthesize the bitwise chain",
                    rop.text(self.src)
                ),
            );
        }
    }

    /// A prefix operator, a lambda or a primary with its postfix operators.
    fn prefix(&mut self) -> Option<Expr> {
        let i = self.pos;
        if !self.starts_operand(i) {
            return None;
        }
        let s = self.span(i);
        let text = self.text(i);
        let kind = self.kind(i);
        if kind == Some(TokenKind::Punct) {
            match text? {
                "-" | "+"
                    if self.glued_after(i)
                        && (text == Some("+") || self.kind(i + 1) == Some(TokenKind::Number)) =>
                {
                    // a signed literal (X4), an axis word `+z`
                    self.pos += 2;
                    let sp = Span::new(s.start, self.span(i + 1).end);
                    return Some(self.postfix(Expr::Atom(sp)));
                }
                "-" | "~" | "?" | "+/-" => {
                    self.pos += 1;
                    return Some(self.prefix_operand(s, UNARY_BP));
                }
                "&" => {
                    self.pos += 1;
                    if self.is_word(self.pos, "mut") {
                        self.pos += 1;
                    }
                    return Some(self.prefix_operand(s, UNARY_BP));
                }
                ".." | "..=" => {
                    self.pos += 1;
                    return Some(self.prefix_operand(s, OpGroup::Concat.bp()));
                }
                "|" => return self.lambda(),
                "." => {
                    self.pos += 2;
                    let sp = Span::new(s.start, self.span(i + 1).end);
                    return Some(self.postfix(Expr::Atom(sp)));
                }
                _ => {
                    self.pos += 1;
                    return Some(self.postfix(Expr::Atom(s)));
                }
            }
        }
        if kind == Some(TokenKind::Word) {
            let w = text?;
            let next_operand = self.starts_operand(i + 1) && self.binop(i + 1).is_none();
            match w {
                "not" => {
                    self.pos += 1;
                    return Some(self.prefix_operand(s, UNARY_BP));
                }
                "try" => {
                    self.pos += 1;
                    return Some(self.prefix_operand(s, OpGroup::Within.bp()));
                }
                "await" if next_operand => {
                    self.pos += 1;
                    return Some(self.prefix_operand(s, OpGroup::Within.bp()));
                }
                _ if TEMPORAL.contains(&w) && next_operand => {
                    self.pos += 1;
                    return Some(self.prefix_operand(s, OpGroup::Implication.bp()));
                }
                _ => {}
            }
        }
        self.pos += 1;
        Some(self.postfix(Expr::Atom(s)))
    }

    fn prefix_operand(&mut self, op: Span, bp: u8) -> Expr {
        match self.expr(bp) {
            Some(e) => Expr::Prefix(op, Box::new(e)),
            None => Expr::Atom(op),
        }
    }

    /// `|a, b| body`; an unclosed bar is a plain atom.
    fn lambda(&mut self) -> Option<Expr> {
        let i = self.pos;
        let close = (i + 1..self.items.len()).find(|&k| self.is_punct(k, "|"))?;
        let ok = (i + 1..close)
            .all(|k| matches!(self.kind(k), Some(TokenKind::Word)) || self.is_punct(k, ","));
        if !ok {
            return None;
        }
        let head = Span::new(self.span(i).start, self.span(close).end);
        self.pos = self.lambda_body_at(close, head);
        match self.expr(0) {
            Some(body) => Some(Expr::Lambda(head, Box::new(body))),
            None => Some(Expr::Atom(head)),
        }
    }

    /// Postfix operators: `.member`, call, index, `#( )`, `<..>` tight after a word, `@ x`,
    /// `with { }`.
    fn postfix(&mut self, mut e: Expr) -> Expr {
        loop {
            let i = self.pos;
            let start = e.span().start;
            let end = match self.items.get(i) {
                Some(Item::Node(n)) if matches!(n.kind, NodeKind::Group(_)) => {
                    // a call, an index, `#( )` (the PEG skips trivia before each)
                    self.pos += 1;
                    n.span.end
                }
                Some(Item::Tok(t)) if t.kind == TokenKind::Punct => match t.text(self.src) {
                    "." if self.kind(i + 1) == Some(TokenKind::Word) => {
                        self.pos += 2;
                        self.span(i + 1).end
                    }
                    "<" if self.glued_before(i) => {
                        let Some(close) = self.type_args_end(i) else {
                            // CST check 12: a `<` tight after a word that opens no valid type
                            // arguments; trivia on one side only is `R10207` (check_trivia)
                            if self.kind(i - 1) == Some(TokenKind::Word) && self.glued_after(i) {
                                let s = self.span(i);
                                self.diag(
                                    "R10201",
                                    s,
                                    "`<` tight after a word opens type arguments that do not close; write a comparison with spaces (`i < n`)",
                                );
                            }
                            break;
                        };
                        self.pos = close + 1;
                        self.span(close).end
                    }
                    "@" => {
                        self.pos += 1;
                        if self.kind(self.pos) == Some(TokenKind::Date) {
                            self.pos += 1;
                        } else if self.expr(OpGroup::Range.bp()).is_none() {
                            self.pos = i;
                            break;
                        }
                        self.span(self.pos - 1).end
                    }
                    _ => break,
                },
                Some(Item::Tok(t))
                    if t.kind == TokenKind::Word
                        && t.text(self.src) == "with"
                        && matches!(self.items.get(i + 1), Some(Item::Node(n)) if n.kind == NodeKind::Block) =>
                {
                    self.pos += 2;
                    self.span(i + 1).end
                }
                _ => break,
            };
            e = Expr::Atom(Span::new(start, end));
        }
        e
    }

    /// The index of the `>` that closes type arguments opened at `open`, if balanced.
    fn type_args_end(&self, open: usize) -> Option<usize> {
        type_args_end(self.items.len(), |k| self.text(k), open)
    }
}

/// The index of the `>` that closes the type arguments opened by the `<` at `open` over `len`
/// significant tokens (`text` gives the text of token `k`, `None` for a nested node), when the
/// angles balance before a `;`, `=`, `{` or `}`, bracket groups nest, and no relational operator
/// stands at the top level of the arguments (rule X3). One function for the entry splitter and
/// the expression parser.
pub(crate) fn type_args_end<'s>(
    len: usize,
    text: impl Fn(usize) -> Option<&'s str>,
    open: usize,
) -> Option<usize> {
    let mut depth: i32 = 0;
    let mut nest: i32 = 0;
    for k in open..len {
        match text(k) {
            Some("(" | "[") => nest += 1,
            Some(")" | "]") => nest -= 1,
            Some("<") if nest == 0 => depth += 1,
            Some(">") if nest == 0 => depth -= 1,
            Some(">>") if nest == 0 => depth -= 2,
            Some("==" | "!=" | "<=" | ">=") if nest == 0 => return None,
            Some(";" | "{" | "=" | "}") => return None,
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

impl ExprParser<'_, '_> {
    /// True when `w` is a word the product reads as syntax: a keyword, a control word or a word
    /// of one of its tables.
    fn table_word(&self, w: &str) -> bool {
        crate::lexer::KW.contains(&w)
            || NOT_OPERAND.contains(&w)
            || TEMPORAL.contains(&w)
            || CONTROL_WORDS.contains(&w)
            || self.product.is_none_or(|p| {
                [
                    Position::Head,
                    Position::Head2,
                    Position::Lead,
                    Position::Clause,
                    Position::Qualifier,
                ]
                .iter()
                .any(|pos| self.table.has(p, w, *pos))
            })
    }

    /// CST check 12 and rule X3: the item at `self.pos` follows the complete operand `lhs` with no
    /// operator between them (`a b`, `a<b>c`), both being plain words or literals. A table word
    /// on either side (`select regulators`, `out u8`, `count 5`) is an entry form the entry
    /// grammar reads, and an operand that ends in a bracket (`[n]u8`) is a type form.
    fn junk_after(&mut self, lhs: &Expr) {
        let Some(Item::Tok(t)) = self.items.get(self.pos) else {
            return;
        };
        let w = t.text(self.src);
        let plain = match t.kind {
            TokenKind::Word => !self.table_word(w),
            TokenKind::Number
            | TokenKind::Hex
            | TokenKind::Bin
            | TokenKind::Code
            | TokenKind::Date
            | TokenKind::String => true,
            _ => false,
        };
        let text = lhs.span().text(self.src);
        let ends_plain = text
            .bytes()
            .next_back()
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'>');
        let last = text
            .rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        let lone_table = self.table_word(last);
        if !plain || !ends_plain || lone_table {
            return;
        }
        let msg = if text.ends_with('>') {
            format!(
                "`{w}` follows type arguments; nothing but an operator, a call or a closer may follow them"
            )
        } else {
            format!("`{w}` follows an operand with no operator between them")
        };
        let s = t.span;
        self.diag("R10201", s, msg);
    }
}

/// Run the expression parser over every run of `items`, appending its diagnostics.
pub(crate) fn check_items(
    src: &str,
    items: &[Item<'_>],
    in_group: bool,
    product: Option<Product>,
    table: &KeywordTable,
    out: &mut Vec<Diagnostic>,
) {
    let mut p = ExprParser {
        src,
        items,
        pos: 0,
        diags: Vec::new(),
        product,
        table,
    };
    // an operand left standing is refused in a group and after the `=` of an entry; before the
    // `=` the run is a head, whose words the entry grammar reads
    let eq = (0..items.len()).find(|&k| p.is_punct(k, "="));
    while p.pos < items.len() {
        let before = p.pos;
        let e = p.expr(0);
        if let Some(e) = &e
            && p.pos > before
            && (in_group || eq.is_some_and(|q| before > q))
        {
            p.junk_after(e);
        }
        if e.is_none() || p.pos == before {
            p.pos = before + 1;
        }
    }
    p.diags
        .dedup_by(|a, b| a.code == b.code && a.span == b.span);
    out.append(&mut p.diags);
}

/// Parse `src` as one expression; returns the tree (when an expression starts the text), the
/// index of the first item not consumed, and the diagnostics. For tests and tools.
pub fn parse_expression(src: &str, product: Option<Product>) -> (Option<Expr>, Vec<Diagnostic>) {
    let parsed = crate::parser::parse_generic(src, product, KeywordTable::builtin());
    let mut diags = parsed.diagnostics;
    let Some(entry) = parsed.cst.entries().next() else {
        return (None, diags);
    };
    let its: Vec<Item<'_>> = entry_items(entry);
    let mut p = ExprParser {
        src,
        items: &its,
        pos: 0,
        diags: Vec::new(),
        product,
        table: KeywordTable::builtin(),
    };
    let e = p.expr(0);
    if let Some(left) = its.get(p.pos).filter(|_| e.is_some()) {
        let t = left.tok().map(|t| t.text(src));
        if !(p.pos + 1 == its.len() && matches!(t, Some(";" | ","))) {
            let s = left.span();
            p.diag(
                "R10201",
                s,
                format!("`{}` does not continue the expression", s.text(src)),
            );
        }
    }
    // juxtaposed atoms inside groups (`f(a b)`) are found by the CST walk
    let mut walked = Vec::new();
    crate::check::run(
        src,
        &parsed.cst,
        product,
        KeywordTable::builtin(),
        &mut walked,
    );
    p.diags.extend(
        walked
            .into_iter()
            .filter(|d| d.code == "R10201" && d.message.contains("follows")),
    );
    p.diags.sort_by_key(|d| d.span.start);
    p.diags
        .dedup_by(|a, b| a.code == b.code && a.span == b.span);
    diags.append(&mut p.diags);
    diags.sort_by_key(|d| d.span.start);
    (e, diags)
}

impl ExprParser<'_, '_> {
    /// The span of the operator at `i`; a second handler (`a orelse b catch c`) is `R10201`: an
    /// expression has one handler (grammar `expr`).
    fn handler_span(&mut self, i: usize, g: OpGroup, lhs: &Expr) -> Span {
        let op = self.span(i);
        if g == OpGroup::Orelse && matches!(lhs, Expr::Binary(OpGroup::Orelse, ..)) {
            let word = op.text(self.src);
            self.diag(
                "R10201",
                op,
                format!("a second handler, `{word}`, in one expression; put a handler that has a handler of its own in parentheses"),
            );
        }
        op
    }

    /// The item after a lambda head that ends at `close`; a block there (`catch |e| { .. }`) is
    /// `R10201`: the body of a lambda is an expression (grammar `lambda`).
    fn lambda_body_at(&mut self, close: usize, head: Span) -> usize {
        let pos = close + 1;
        if matches!(self.items.get(pos), Some(Item::Node(n)) if n.kind == NodeKind::Block) {
            let at = Span::new(self.span(pos).start, self.span(pos).start + 1);
            let text = head.text(self.src);
            self.diag(
                "R10201",
                at,
                format!("a block after `{text}`; the body of a lambda is an expression"),
            );
        }
        pos
    }
}
