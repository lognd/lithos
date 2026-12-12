//! The CANON K7 semantic-hash normaliser (lithos 13.4, 4.10 IC-AST): an expression to the K7
//! S-expression of the K7 Tag table, hashed by `regolith_hash::k7_hash`.
//!
//! Steps (1)-(6) of CANON K7 over expressions: trivia, comments and grouping parentheses never
//! reach the tree; a unit literal becomes `(qty (num m) (dim d) (kind k))` with `m` base-SI and
//! exact (offset applied, the literal's sign included), a log-view literal `(qtylog ..)`; a
//! name the resolver maps to a `const` is replaced by its S-expression, any other resolved
//! name is `(path p)`, a bound (lambda) or unresolved word `(name w)`; one node per operator
//! application, nothing folded or reordered.
//!
//! Not covered yet (each an `Err`, never a guess): items, `keyed` entries, statements, types
//! and the K34 term (the Fallback rule needs the full PEG), `match`/`if`/`select`/blocks,
//! `with { }`, a parenthesized tuple, type arguments, prefix `?`/`+/-`, axis words (`+z`),
//! `SUBJECT` and package `CODE` tokens, and `source`/`because` clauses (step 2 drops them).

use std::sync::OnceLock;

use regolith_hash::{Sexp, Sha256, k7_hash, to_canonical};
use regolith_num::Exact;
use regolith_units::{Base, UnitTable};

use crate::cst::{Delim, Node, NodeKind};
use crate::diag::Level;
use crate::expr::{Expr, ExprParser, Item, OpGroup, items};
use crate::keywords::{KeywordTable, Product};
use crate::lexer::TokenKind;
use crate::pos::Span;

/// What a name (a dotted path as written) resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// A fully qualified canonical path (`(path p)`).
    Path(String),
    /// A `const`: the S-expression of its defining expression, already normalised.
    Const(Sexp),
}

/// The resolver `regolith-tir` supplies at stage 2 (lithos 13.4; a test implements it over a
/// map). `name` is a dotted path as written; the normaliser asks for the longest prefix first.
pub trait ResolveCtx {
    /// The resolution of `name` at `at`, or `None` for a word that names nothing in scope.
    fn resolve(&self, name: &str, at: Span) -> Option<Resolution>;
}

/// The normaliser could not build the K7 tree: a refused or not-yet-covered form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormaliseError {
    /// Where.
    pub span: Span,
    /// Why.
    pub message: String,
}

fn err<T>(span: Span, message: impl Into<String>) -> Result<T, NormaliseError> {
    Err(NormaliseError {
        span,
        message: message.into(),
    })
}

/// The K7 S-expression of `src`, one expression in a source of `product`.
///
/// # Errors
/// A stage-1 error in `src`, not exactly one expression, an unknown unit, or a form the
/// normaliser does not cover yet (module doc).
pub fn semantic_sexp(
    src: &str,
    product: Option<Product>,
    ctx: &dyn ResolveCtx,
) -> Result<Sexp, NormaliseError> {
    let table = KeywordTable::builtin();
    let parsed = crate::parser::parse_generic(src, product, table);
    if let Some(d) = parsed
        .diagnostics
        .iter()
        .find(|d| d.level() == Level::Error)
    {
        return err(d.span, format!("{} {}", d.code, d.message));
    }
    let mut entries = parsed.cst.entries();
    let Some(entry) = entries.next() else {
        return err(Span::default(), "no expression");
    };
    if let Some(e) = entries.next() {
        return err(e.span, "more than one entry");
    }
    let mut its: Vec<Item<'_>> = items(entry)
        .into_iter()
        .filter(|i| !matches!(i, Item::Node(n) if matches!(n.kind, NodeKind::Attr | NodeKind::InnerAttr)))
        .collect();
    if let Some(Item::Tok(t)) = its.last()
        && t.kind == TokenKind::Punct
        && matches!(t.text(src), ";" | ",")
    {
        its.pop();
    }
    let mut n = Norm {
        src,
        product,
        table,
        ctx,
        bound: Vec::new(),
    };
    n.run(&its)
}

/// CANON K7 (6): `sha256(lp("lithos.k7.sexp") enc(root))` of [`semantic_sexp`].
///
/// # Errors
/// As [`semantic_sexp`].
pub fn semantic_hash(
    src: &str,
    product: Option<Product>,
    ctx: &dyn ResolveCtx,
) -> Result<Sha256, NormaliseError> {
    semantic_sexp(src, product, ctx).map(|s| k7_hash(&s))
}

fn units() -> &'static UnitTable {
    static T: OnceLock<UnitTable> = OnceLock::new();
    T.get_or_init(|| UnitTable::core().expect("the core unit table builds"))
}

/// `registry/units.tsv`: symbol, kind cell, prefixes.
const UNITS_TSV: &str = include_str!("../../../../docs/spec/lithos/registry/units.tsv");

const SI_PREFIXES: &[&str] = &[
    "da", "Q", "R", "Y", "Z", "E", "P", "T", "G", "M", "k", "h", "d", "c", "m", "u", "n", "p", "f",
    "a", "z", "y", "r", "q",
];
const BINARY_PREFIXES: &[&str] = &["Ki", "Mi", "Gi", "Ti", "Pi", "Ei"];
const LOG_UNITS: &[&str] = &["dB", "dBV", "dBm", "dBc"];

fn tsv_row(sym: &str) -> Option<(&'static str, &'static str)> {
    UNITS_TSV.lines().skip(1).find_map(|l| {
        let mut f = l.split('\t');
        (f.next()? == sym).then(|| (f.next().unwrap_or(""), f.next().unwrap_or("")))
    })
}

/// The K7 kind name of a unit symbol (CANON K7 (3), K22): the registry kind cell up to its
/// first ` (`, spaces as `_`; a prefixed symbol takes its row's kind. A compound or a symbol
/// with no registry row has no kind name (empty).
fn kind_name(sym: &str) -> String {
    let row = tsv_row(sym).or_else(|| {
        SI_PREFIXES
            .iter()
            .filter_map(|p| sym.strip_prefix(p))
            .filter_map(tsv_row)
            .find(|(_, pre)| pre.split(',').any(|x| x.trim() == "si"))
            .or_else(|| {
                BINARY_PREFIXES
                    .iter()
                    .filter_map(|p| sym.strip_prefix(p))
                    .filter_map(tsv_row)
                    .find(|(_, pre)| pre.contains("binary"))
            })
    });
    row.map(|(kind, _)| {
        kind.split(" (")
            .next()
            .unwrap_or("")
            .trim()
            .replace(' ', "_")
    })
    .unwrap_or_default()
}

const BASES: &[(Base, &str)] = &[
    (Base::M, "m"),
    (Base::Kg, "kg"),
    (Base::S, "s"),
    (Base::A, "A"),
    (Base::K, "K"),
    (Base::Mol, "mol"),
    (Base::Cd, "cd"),
    (Base::Rad, "rad"),
    (Base::Sa, "Sa"),
    (Base::Count, "count"),
    (Base::Cycles, "cycles"),
    (Base::Levels, "levels"),
    (Base::Bit, "bit"),
    (Base::Op, "op"),
];

/// The dimension string of CANON K7 (3).
fn dim_string(d: &regolith_units::Dim) -> String {
    let mut parts: Vec<(&str, String)> = BASES
        .iter()
        .filter_map(|(b, name)| {
            let (n, den) = d.exponent(*b);
            (n != 0).then(|| {
                let e = Exact::ratio(i64::from(n), i64::from(den)).expect("non-zero denominator");
                (*name, to_canonical(&e))
            })
        })
        .collect();
    parts.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    parts
        .iter()
        .map(|(n, e)| format!("{n}^{e}"))
        .collect::<Vec<_>>()
        .join("*")
}

/// The numeric prefix of a NUMBER token (digits, groups, fraction, exponent) and its unit.
fn split_number(text: &str) -> (&str, &str) {
    let b = text.as_bytes();
    let digits = |mut i: usize| {
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
            i += 1;
        }
        i
    };
    let mut e = digits(0);
    if b.get(e) == Some(&b'.') && b.get(e + 1).is_some_and(u8::is_ascii_digit) {
        e = digits(e + 1);
    }
    if matches!(b.get(e), Some(b'e' | b'E')) {
        let mut k = e + 1;
        if matches!(b.get(k), Some(b'+' | b'-')) {
            k += 1;
        }
        if b.get(k).is_some_and(u8::is_ascii_digit) {
            e = digits(k);
        }
    }
    let unit = &text[e..];
    let unit = unit
        .strip_prefix('[')
        .and_then(|u| u.strip_suffix(']'))
        .unwrap_or(unit);
    (&text[..e], unit)
}

fn number(text: &str, negative: bool, span: Span) -> Result<Sexp, NormaliseError> {
    let (num, unit) = split_number(text);
    let Ok(mut mag) = Exact::from_decimal(num) else {
        return err(span, format!("`{num}` is not a decimal"));
    };
    if negative {
        mag = Exact::zero()
            .checked_sub(&mag)
            .map_err(|e| NormaliseError {
                span,
                message: format!("{e:?}"),
            })?;
    }
    if unit.is_empty() {
        return Ok(Sexp::leaf("num", &to_canonical(&mag)));
    }
    if LOG_UNITS.contains(&unit) {
        return Ok(Sexp::node(
            "qtylog",
            vec![
                Sexp::leaf("num", &to_canonical(&mag)),
                Sexp::leaf("unit", unit),
            ],
        ));
    }
    let u = match units().parse_unit(unit) {
        Ok(u) => u,
        Err(e) => return err(span, format!("{} `{unit}`", e.code())),
    };
    let inexact = |_| NormaliseError {
        span,
        message: format!("`{text}` has no exact base-SI magnitude"),
    };
    let mut m = mag.checked_mul(u.scale()).map_err(inexact)?;
    if let Some(o) = u.offset() {
        m = m.checked_add(o).map_err(inexact)?;
    }
    Ok(Sexp::node(
        "qty",
        vec![
            Sexp::leaf("num", &to_canonical(&m)),
            Sexp::leaf("dim", &dim_string(&u.dim())),
            Sexp::leaf("kind", &kind_name(unit)),
        ],
    ))
}

/// `<width>:<lower-case hex>` of a `0x`/`0b` pattern literal.
fn bits(text: &str, hex: bool) -> String {
    let digits: String = text[2..].chars().filter(|c| *c != '_').collect();
    if hex {
        return format!("{}:{}", digits.len() * 4, digits.to_ascii_lowercase());
    }
    let w = digits.len();
    let pad = (4 - w % 4) % 4;
    let padded: String = "0".repeat(pad) + &digits;
    let hexs: String = padded
        .as_bytes()
        .chunks(4)
        .map(|c| {
            let v = c.iter().fold(0u32, |a, b| a * 2 + u32::from(*b - b'0'));
            char::from_digit(v, 16).expect("nibble")
        })
        .collect();
    format!("{w}:{hexs}")
}

/// A string literal's bytes after escape processing (3.2 Strings).
fn unescape(text: &str, span: Span) -> Result<String, NormaliseError> {
    let inner = &text[1..text.len() - 1];
    let mut out = String::new();
    let mut cs = inner.chars();
    while let Some(c) = cs.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match cs.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('0') => out.push('\0'),
            Some('{') => out.push('{'),
            Some('}') => out.push('}'),
            Some('x') => {
                let h: String = cs.by_ref().take(2).collect();
                match u8::from_str_radix(&h, 16) {
                    Ok(v) if v.is_ascii() => out.push(char::from(v)),
                    _ => return err(span, format!("escape `\\x{h}`")),
                }
            }
            other => return err(span, format!("escape `\\{}`", other.unwrap_or(' '))),
        }
    }
    Ok(out)
}

fn op(s: &str) -> Sexp {
    Sexp::leaf("op", s)
}

fn nil() -> Sexp {
    Sexp::leaf("nil", "")
}

/// The items inside a bracket group, its delimiters dropped.
fn inner(n: &Node) -> Vec<Item<'_>> {
    let mut v = items(n);
    if matches!(v.first(), Some(Item::Tok(t)) if t.kind == TokenKind::Punct) {
        v.remove(0);
    }
    if matches!(v.last(), Some(Item::Tok(t)) if t.kind == TokenKind::Punct) {
        v.pop();
    }
    v
}

struct Norm<'a> {
    src: &'a str,
    product: Option<Product>,
    table: &'a KeywordTable,
    ctx: &'a dyn ResolveCtx,
    bound: Vec<String>,
}

impl<'a> Norm<'a> {
    fn text(&self, it: Item<'_>) -> Option<&'a str> {
        it.tok().map(|t| t.span.text(self.src))
    }

    fn is_punct(&self, it: Option<&Item<'_>>, p: &str) -> bool {
        matches!(it, Some(Item::Tok(t)) if t.kind == TokenKind::Punct && t.text(self.src) == p)
    }

    fn parser<'b>(&self, its: &'b [Item<'a>]) -> ExprParser<'a, 'b> {
        ExprParser {
            src: self.src,
            items: its,
            pos: 0,
            diags: Vec::new(),
            product: self.product,
            table: self.table,
        }
    }

    /// Exactly one expression over `its`.
    fn run(&mut self, its: &[Item<'a>]) -> Result<Sexp, NormaliseError> {
        let mut p = self.parser(its);
        let Some(e) = p.expr(0) else {
            let at = its.first().map_or_else(Span::default, |i| i.span());
            return err(at, "no expression");
        };
        if let Some(d) = p.diags.iter().find(|d| d.level() == Level::Error) {
            return err(d.span, format!("{} {}", d.code, d.message));
        }
        if let Some(rest) = its.get(p.pos) {
            return err(rest.span(), "more than one expression");
        }
        self.lower(&e, its)
    }

    fn lower(&mut self, expr: &Expr, its: &[Item<'a>]) -> Result<Sexp, NormaliseError> {
        match expr {
            Expr::Atom(s) => self.atom(*s, its),
            Expr::Prefix(o_span, x_expr) => {
                let t = o_span.text(self.src);
                if o_span.start >= x_expr.span().end {
                    // postfix `a..`: an open upper end
                    return Ok(Sexp::node(
                        "range",
                        vec![op(t), self.lower(x_expr, its)?, nil()],
                    ));
                }
                let operand = self.lower(x_expr, its)?;
                Ok(match t {
                    "-" | "~" | "not" => Sexp::node("un", vec![op(t), operand]),
                    "&" => {
                        let between = &self.src[o_span.end as usize..x_expr.span().start as usize];
                        let o2 = if between.trim() == "mut" { "&mut" } else { "&" };
                        Sexp::node("un", vec![op(o2), operand])
                    }
                    "try" | "await" => Sexp::node(t, vec![operand]),
                    "always" | "never" | "eventually" | "next" => {
                        Sexp::node("temporal", vec![op(t), operand])
                    }
                    ".." | "..=" => Sexp::node("range", vec![op(t), nil(), operand]),
                    _ => return err(*o_span, format!("prefix `{t}` is not normalised yet")),
                })
            }
            Expr::Binary(group, o_span, lhs, rhs) => {
                let t = o_span.text(self.src);
                let lhs = self.lower(lhs, its)?;
                let rhs = self.lower(rhs, its)?;
                Ok(match (group, t) {
                    (OpGroup::Orelse, _) => Sexp::node("orelse", vec![lhs, rhs]),
                    (OpGroup::Within, _) => Sexp::node("within", vec![lhs, rhs]),
                    (OpGroup::Range, _) => Sexp::node("range", vec![op(t), lhs, rhs]),
                    (OpGroup::Band, "+/-") => Sexp::node("tol", vec![lhs, rhs]),
                    (OpGroup::Band, "~") => Sexp::node("dist", vec![lhs, rhs]),
                    _ => Sexp::node("bin", vec![op(t), lhs, rhs]),
                })
            }
            Expr::Lambda(head, body) => {
                let h = head.text(self.src);
                let params: Vec<String> = h
                    .trim_matches('|')
                    .split(',')
                    .map(|p| p.trim().to_owned())
                    .filter(|p| !p.is_empty())
                    .collect();
                let depth = self.bound.len();
                self.bound.extend(params.iter().cloned());
                let lowered = self.lower(body, its);
                self.bound.truncate(depth);
                let names = params.iter().map(|p| Sexp::leaf("name", p)).collect();
                Ok(Sexp::node(
                    "lambda",
                    vec![Sexp::node("list", names), lowered?],
                ))
            }
        }
    }

    /// Comma-separated runs of `its`; a trailing comma is dropped.
    fn split<'b>(
        &self,
        its: &'b [Item<'a>],
        sep: &str,
    ) -> Result<Vec<&'b [Item<'a>]>, NormaliseError> {
        let mut out = Vec::new();
        let mut start = 0;
        for (i, it) in its.iter().enumerate() {
            if self.is_punct(Some(it), sep) {
                if i == start {
                    return err(it.span(), format!("empty element before `{sep}`"));
                }
                out.push(&its[start..i]);
                start = i + 1;
            }
        }
        if start < its.len() {
            out.push(&its[start..]);
        }
        Ok(out)
    }

    /// One argument or list element: `name: value` is `narg`.
    fn arg(&mut self, its: &[Item<'a>]) -> Result<Sexp, NormaliseError> {
        if its.len() > 2
            && matches!(its[0], Item::Tok(t) if t.kind == TokenKind::Word)
            && self.is_punct(its.get(1), ":")
        {
            let name = self.text(its[0]).unwrap_or_default();
            let v = self.run(&its[2..])?;
            return Ok(Sexp::node("narg", vec![Sexp::leaf("name", name), v]));
        }
        self.run(its)
    }

    fn args(&mut self, n: &'a Node) -> Result<Vec<Sexp>, NormaliseError> {
        let inn = inner(n);
        let parts = self.split(&inn, ",")?;
        parts.into_iter().map(|p| self.arg(p)).collect()
    }

    fn name_or_path(&self, words: &[(&'a str, Span)]) -> (Sexp, usize) {
        let first = words[0];
        if self.bound.iter().any(|b| b == first.0) {
            return (Sexp::leaf("name", first.0), 1);
        }
        for n in (1..=words.len()).rev() {
            let path: Vec<&str> = words[..n].iter().map(|w| w.0).collect();
            let at = Span::new(first.1.start, words[n - 1].1.end);
            match self.ctx.resolve(&path.join("."), at) {
                Some(Resolution::Path(p)) => return (Sexp::leaf("path", &p), n),
                Some(Resolution::Const(s)) => return (s, n),
                None => {}
            }
        }
        (Sexp::leaf("name", first.0), 1)
    }

    /// A primary and its postfix operators over the items `span` covers.
    fn atom(&mut self, span: Span, its: &[Item<'a>]) -> Result<Sexp, NormaliseError> {
        let lo = its.partition_point(|i| i.span().start < span.start);
        let hi = its.partition_point(|i| i.span().end <= span.end);
        let sub = &its[lo..hi];
        let (cur, k) = self.primary(span, sub)?;
        self.postfix(cur, k, sub)
    }

    /// The primary at the start of `sub`, and the index of the first item after it.
    fn primary(&mut self, span: Span, sub: &[Item<'a>]) -> Result<(Sexp, usize), NormaliseError> {
        let Some(&first) = sub.first() else {
            return err(span, "empty atom");
        };
        let mut k = 1;
        let cur =
            match first {
                Item::Node(n) => match n.kind {
                    NodeKind::Group(Delim::Paren) => {
                        let inn = inner(n);
                        if inn.iter().any(|i| self.is_punct(Some(i), ",")) {
                            return err(n.span, "a parenthesized tuple is not normalised yet");
                        }
                        self.run(&inn)?
                    }
                    NodeKind::Group(Delim::Bracket) => {
                        let inn = inner(n);
                        let parts = self.split(&inn, ",")?;
                        let elems = parts
                            .into_iter()
                            .map(|p| self.arg(p))
                            .collect::<Result<Vec<_>, _>>()?;
                        Sexp::node("list", elems)
                    }
                    _ => return err(n.span, "a block or this group is not normalised yet"),
                },
                Item::Tok(t) => {
                    let text = t.text(self.src);
                    match t.kind {
                        TokenKind::Number => number(text, false, t.span)?,
                        TokenKind::Hex => Sexp::leaf("bits", &bits(text, true)),
                        TokenKind::Bin => Sexp::leaf("bits", &bits(text, false)),
                        TokenKind::String => Sexp::leaf("str", &unescape(text, t.span)?),
                        TokenKind::Date => Sexp::leaf("date", text),
                        TokenKind::Punct if matches!(text, "-" | "+") => {
                            let Some(Item::Tok(n)) = sub.get(1).copied().filter(
                                |i| matches!(i, Item::Tok(n) if n.kind == TokenKind::Number),
                            ) else {
                                return err(t.span, format!("`{text}` here is not normalised yet"));
                            };
                            k = 2;
                            number(n.text(self.src), text == "-", n.span)?
                        }
                        TokenKind::Punct if text == "." => {
                            let Some(w) = sub.get(1).and_then(|i| self.text(*i)) else {
                                return err(t.span, "`.` without a word");
                            };
                            k = 2;
                            Sexp::leaf("name", w)
                        }
                        TokenKind::Word if matches!(text, "true" | "false" | "none" | "auto") => {
                            Sexp::leaf("kw", text)
                        }
                        TokenKind::Word => {
                            let mut words = vec![(text, t.span)];
                            while self.is_punct(sub.get(k), ".")
                                && let Some(Item::Tok(w)) = sub.get(k + 1)
                                && w.kind == TokenKind::Word
                            {
                                words.push((w.text(self.src), w.span));
                                k += 2;
                            }
                            let (base, used) = self.name_or_path(&words);
                            let mut s = base;
                            for w in &words[used..] {
                                s = Sexp::node("member", vec![s, Sexp::leaf("name", w.0)]);
                            }
                            s
                        }
                        _ => return err(t.span, format!("`{text}` is not normalised yet")),
                    }
                }
            };
        Ok((cur, k))
    }

    /// Postfix operators from `sub[k]` on, applied to `cur`.
    fn postfix(
        &mut self,
        mut cur: Sexp,
        mut k: usize,
        sub: &[Item<'a>],
    ) -> Result<Sexp, NormaliseError> {
        while k < sub.len() {
            let it = sub[k];
            match it {
                Item::Node(n) => {
                    k += 1;
                    cur = match n.kind {
                        NodeKind::Group(Delim::Paren) => {
                            let mut c = vec![cur];
                            c.extend(self.args(n)?);
                            Sexp::node("call", c)
                        }
                        NodeKind::Group(Delim::Elab) => {
                            let mut c = vec![cur];
                            c.extend(self.args(n)?);
                            Sexp::node("elab", c)
                        }
                        NodeKind::Group(Delim::Bracket) => {
                            let inn = inner(n);
                            if inn.iter().any(|i| self.is_punct(Some(i), ":")) {
                                let at = inn
                                    .iter()
                                    .position(|i| self.is_punct(Some(i), ":"))
                                    .unwrap_or(0);
                                let lo = if at == 0 {
                                    nil()
                                } else {
                                    self.run(&inn[..at])?
                                };
                                let hi = if at + 1 == inn.len() {
                                    nil()
                                } else {
                                    self.run(&inn[at + 1..])?
                                };
                                Sexp::node("slice", vec![cur, lo, hi])
                            } else {
                                let mut c = vec![cur];
                                for p in self.split(&inn, ",")? {
                                    c.push(self.run(p)?);
                                }
                                Sexp::node("index", c)
                            }
                        }
                        _ => return err(n.span, "a block after a value is not normalised yet"),
                    };
                }
                Item::Tok(t) => {
                    let text = t.text(self.src);
                    match text {
                        "." => {
                            let Some(w) = sub.get(k + 1).and_then(|i| self.text(*i)) else {
                                return err(t.span, "`.` without a member");
                            };
                            cur = Sexp::node("member", vec![cur, Sexp::leaf("name", w)]);
                            k += 2;
                        }
                        "@" => {
                            if let Some(Item::Tok(d)) = sub.get(k + 1)
                                && d.kind == TokenKind::Date
                            {
                                cur = Sexp::node(
                                    "at",
                                    vec![cur, Sexp::leaf("date", d.text(self.src))],
                                );
                                k += 2;
                                continue;
                            }
                            let rest = &sub[k + 1..];
                            let mut p = self.parser(rest);
                            let Some(e) = p.expr(OpGroup::Range.bp()) else {
                                return err(t.span, "`@` without an operand");
                            };
                            let used = p.pos;
                            let operand = self.lower(&e, rest)?;
                            cur = Sexp::node("at", vec![cur, operand]);
                            k += 1 + used;
                        }
                        _ => return err(t.span, format!("postfix `{text}` is not normalised yet")),
                    }
                }
            }
        }
        Ok(cur)
    }
}
