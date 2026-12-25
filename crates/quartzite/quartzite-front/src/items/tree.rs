//! Token trees of one CST entry and the value forms of the slice subset (slice 2 plan 3.1): a path,
//! a call with positional and named arguments, an index range, a list, a spread, a method call on
//! a value (`a.ch(1).pwm(..)`), `not`, unary `-`, the infix operators (`* /`, `+ -`, the
//! comparisons, `+/-`, `..` and `..=`, tightest first) and the literals. Anything else is an [`Unsup`] naming its first token, its place and, in plain words,
//! what the toolchain reads there instead.

use regolith_syntax::{Delim, Element, Node, NodeKind, Span, Token, TokenKind};

/// A form outside the subset before it is located (decision N14-L417): the form as written, the
/// bytes it covers (`None`: the item the reader was in) and a plain-words sentence.
#[derive(Debug, Clone)]
pub(crate) struct Unsup {
    /// The form, as its first token is written.
    pub(crate) form: String,
    /// The bytes; `None` is the enclosing item.
    pub(crate) at: Option<Span>,
    /// What is not supported and what is read instead.
    pub(crate) what: String,
}

impl Unsup {
    /// `form` at `at`, described by `what`.
    pub(crate) fn new(form: impl Into<String>, at: Span, what: impl Into<String>) -> Unsup {
        Unsup {
            form: form.into(),
            at: Some(at),
            what: what.into(),
        }
    }

    /// `form`, at the enclosing item, described by `what`.
    pub(crate) fn item(form: impl Into<String>, what: impl Into<String>) -> Unsup {
        Unsup {
            form: form.into(),
            at: None,
            what: what.into(),
        }
    }
}

/// One token tree: a token, a bracket group without its brackets, or a block.
#[derive(Debug, Clone)]
pub(crate) enum Tt<'n> {
    /// A token that is not trivia.
    Tok(Token),
    /// `( .. )` or `[ .. ]`, its inner trees.
    Group(Delim, Vec<Tt<'n>>, Span),
    /// `{ .. }`.
    Block(&'n Node),
}

impl Tt<'_> {
    /// The bytes it covers.
    pub(crate) fn span(&self) -> Span {
        match self {
            Tt::Tok(t) => t.span,
            Tt::Group(_, _, s) => *s,
            Tt::Block(n) => n.span,
        }
    }
}

/// The trees of an entry, its terminator dropped.
pub(crate) fn entry_trees<'n>(entry: &'n Node, src: &str) -> Vec<Tt<'n>> {
    let mut out = trees(entry);
    if let Some(Tt::Tok(t)) = out.last()
        && t.kind == TokenKind::Punct
        && matches!(t.text(src), ";" | ",")
    {
        out.pop();
    }
    out
}

fn trees(n: &Node) -> Vec<Tt<'_>> {
    let mut out = Vec::new();
    for c in &n.children {
        match c {
            Element::Token(t) if !t.kind.is_trivia() => out.push(Tt::Tok(*t)),
            Element::Token(_) => {}
            Element::Node(m) => match m.kind {
                NodeKind::Group(d) => {
                    let mut inner = trees(m);
                    // The open and close brackets are the first and last tokens of a group.
                    if matches!(inner.first(), Some(Tt::Tok(_))) {
                        inner.remove(0);
                    }
                    if matches!(inner.last(), Some(Tt::Tok(_))) {
                        inner.pop();
                    }
                    out.push(Tt::Group(d, inner, m.span));
                }
                _ => out.push(Tt::Block(m)),
            },
        }
    }
    out
}

/// The text a refusal names for a tree: the token, or its open bracket.
pub(crate) fn describe(t: &Tt<'_>, src: &str) -> String {
    match t {
        Tt::Tok(k) => k.text(src).to_owned(),
        Tt::Group(Delim::Paren, ..) => "(".to_owned(),
        Tt::Group(Delim::Bracket, ..) => "[".to_owned(),
        Tt::Group(Delim::Elab, ..) => "#(".to_owned(),
        Tt::Block(_) => "{".to_owned(),
    }
}

/// The refusal of the first tree of `rest`, where the reader expected `expected` (a plain-words
/// phrase: "a statement `<state> = <expr>;` or `<param>.set(<expr>);`"). An empty `rest` is the
/// end of the entry, at the enclosing item.
pub(crate) fn unsupported_at(rest: &[Tt<'_>], src: &str, expected: &str) -> Unsup {
    match rest.first() {
        Some(t) => {
            let form = describe(t, src);
            Unsup::new(
                form.clone(),
                t.span(),
                format!("`{form}` here; this toolchain reads {expected}"),
            )
        }
        None => Unsup::item(
            "end of entry",
            format!("the entry ends early; this toolchain reads {expected}"),
        ),
    }
}

/// The word text of a tree, if it is a word token.
pub(crate) fn word<'s>(t: &Tt<'_>, src: &'s str) -> Option<&'s str> {
    match t {
        Tt::Tok(k) if k.kind == TokenKind::Word => Some(k.text(src)),
        _ => None,
    }
}

/// Whether a tree is the punctuation `p`.
pub(crate) fn is_punct(t: &Tt<'_>, src: &str, p: &str) -> bool {
    matches!(t, Tt::Tok(k) if k.kind == TokenKind::Punct && k.text(src) == p)
}

/// Split trees at top-level `,` tokens; an empty trailing part is dropped.
pub(crate) fn split_commas<'a, 'n>(ts: &'a [Tt<'n>], src: &str) -> Vec<&'a [Tt<'n>]> {
    let mut out = Vec::new();
    let mut start = 0;
    // inside the `<..>` of `fixed<iN, frac: f>`, `fixed<int<lo..=hi>, frac: f>` and `pct<u16, lo..=hi>` a comma
    // separates no part: a depth, since the repr of a `fixed` may itself be `int<..>`
    let mut angle = 0usize;
    for (i, t) in ts.iter().enumerate() {
        if is_punct(t, src, "<")
            && i > 0
            && matches!(word(&ts[i - 1], src), Some("fixed" | "pct" | "int"))
        {
            angle += 1;
        } else if is_punct(t, src, ">") {
            angle = angle.saturating_sub(1);
        } else if is_punct(t, src, ",") && angle == 0 {
            out.push(&ts[start..i]);
            start = i + 1;
        }
    }
    if start < ts.len() {
        out.push(&ts[start..]);
    }
    out
}

/// A value of the subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum V {
    /// A bare word, `true` and `false` included.
    Word(String),
    /// `.<word>`.
    Dot(String),
    /// `a.b[.c..]`, two segments or more.
    Path(Vec<String>),
    /// `<path or word>(<args>)`.
    Call(Vec<String>, Vec<Arg>),
    /// `<path>[<lo>..<hi>]`.
    Index(Vec<String>, u64, u64),
    /// `[a, b, ..]`.
    List(Vec<Val>),
    /// `..<path>`.
    Spread(Vec<String>),
    /// An integer literal, decimal or hex.
    Int(u64),
    /// A decimal number with a glued unit, as written.
    Qty(String),
    /// A string literal without its quotes.
    Str(String),
    /// `not <v>`.
    Not(Box<Val>),
    /// `<word> <call>`: a value with a suffix call, `unchecked assumed(..)`.
    Suffixed(String, Box<Val>),
    /// `-<v>`.
    Neg(Box<Val>),
    /// `<l> <op> <r>`: the operator, its bytes and its operands.
    Binary(String, Span, Box<Val>, Box<Val>),
    /// A `fixed<iN, frac: f>` or `int<a..=b>` type written as a call argument, as its text.
    Ty(String),
    /// `<v> orelse return` and `<v> catch return`: the `none` or the error ends the release
    /// (15.5); the word that is written and its bytes.
    OrReturn(Box<Val>, String, Span),
    /// `&<v>`: a reference to a `state` (4.12 `&st`).
    Ref(Box<Val>),
    /// `<v>.<name>` after a call or another value that is no path, with its `(..)` when written.
    Method(Box<Val>, String, Option<Vec<Arg>>),
}

/// A value and its span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Val {
    /// The form.
    pub(crate) v: V,
    /// The bytes it covers.
    pub(crate) span: Span,
}

/// A call argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Arg {
    /// `name:` of a named argument.
    pub(crate) name: Option<String>,
    /// The bytes of the written name.
    pub(crate) name_span: Option<Span>,
    /// The value.
    pub(crate) val: Val,
}

fn join(a: Span, b: Span) -> Span {
    Span::new(a.start.min(b.start), a.end.max(b.end))
}

/// The infix operators, loosest binding first.
const LEVELS: [&[&str]; 5] = [
    &["..=", ".."],
    &["+/-"],
    &["==", "!=", "<=", ">=", "<", ">"],
    &["+", "-", "+|", "-|", "+%", "-%"],
    &["*", "*|", "/", "%", "/_", "/^", "/~", "/!"],
];

/// Parse the whole of `ts` as one value.
pub(crate) fn value(ts: &[Tt<'_>], src: &str) -> Result<Val, Unsup> {
    let (v, used) = disjunction(ts, src)?;
    let rest = &ts[used..];
    if rest.is_empty() {
        return Ok(v);
    }
    // `<v> orelse return`, `<v> catch return`: the handled read.
    if let [o, r] = rest
        && let Some(w @ ("orelse" | "catch")) = word(o, src)
        && word(r, src) == Some("return")
    {
        let span = join(v.span, r.span());
        return Ok(Val {
            v: V::OrReturn(Box::new(v), w.to_owned(), o.span()),
            span,
        });
    }
    // `<word> assumed(..)`: the one suffix form of the subset.
    if let V::Word(w) = &v.v
        && word(&rest[0], src) == Some("assumed")
    {
        let (call, used2) = primary(rest, src)?;
        if used2 == rest.len() {
            let span = join(v.span, call.span);
            return Ok(Val {
                v: V::Suffixed(w.clone(), Box::new(call)),
                span,
            });
        }
        return Err(unsupported_at(&rest[used2..], src, "the end of the value"));
    }
    Err(unsupported_at(rest, src, "the end of the value"))
}

/// `<v> or <v> ..`: the boolean-or group, looser than the boolean-and group (grammar rule 19) and
/// than every infix level, joined left to right. The two groups are unrelated: the grammar refuses
/// `a and b or c` (`R10205`) before this reads it.
fn disjunction(ts: &[Tt<'_>], src: &str) -> Result<(Val, usize), Unsup> {
    logic_chain(ts, src, "or", conjunction)
}

/// `<v> and <v> ..`: the boolean-and group, looser than every infix level (grammar rule 19), joined
/// left to right.
fn conjunction(ts: &[Tt<'_>], src: &str) -> Result<(Val, usize), Unsup> {
    logic_chain(ts, src, "and", |ts, src| infix(ts, src, 0))
}

/// A reader of one operand: the value and the tokens it used.
type Operand = fn(&[Tt<'_>], &str) -> Result<(Val, usize), Unsup>;

/// The operands of one boolean group (`op`), each read by `operand`, joined left to right.
fn logic_chain(
    ts: &[Tt<'_>],
    src: &str,
    op: &str,
    operand: Operand,
) -> Result<(Val, usize), Unsup> {
    let (mut lhs, mut used) = operand(ts, src)?;
    while let Some(t) = ts.get(used)
        && word(t, src) == Some(op)
    {
        let (rhs, more) = operand(&ts[used + 1..], src)?;
        used += 1 + more;
        let span = join(lhs.span, rhs.span);
        lhs = Val {
            v: V::Binary(op.to_owned(), t.span(), Box::new(lhs), Box::new(rhs)),
            span,
        };
    }
    Ok((lhs, used))
}

/// The operands of level `level` and tighter, joined left to right.
fn infix(ts: &[Tt<'_>], src: &str, level: usize) -> Result<(Val, usize), Unsup> {
    let Some(ops) = LEVELS.get(level) else {
        return prefix(ts, src);
    };
    let (mut lhs, mut used) = infix(ts, src, level + 1)?;
    while let Some(t) = ts.get(used)
        && let Some(op) = ops.iter().find(|op| is_punct(t, src, op))
    {
        let (rhs, more) = infix(&ts[used + 1..], src, level + 1)?;
        used += 1 + more;
        let span = join(lhs.span, rhs.span);
        lhs = Val {
            v: V::Binary((*op).to_owned(), t.span(), Box::new(lhs), Box::new(rhs)),
            span,
        };
    }
    Ok((lhs, used))
}

/// `not <v>`, `-<v>`, or a value with its method calls.
fn prefix(ts: &[Tt<'_>], src: &str) -> Result<(Val, usize), Unsup> {
    if let Some(first) = ts.first() {
        if is_punct(first, src, "&") {
            let (inner, used) = prefix(&ts[1..], src)?;
            let span = join(first.span(), inner.span);
            let v = V::Ref(Box::new(inner));
            return Ok((Val { v, span }, used + 1));
        }
        let not = word(first, src) == Some("not");
        if not || is_punct(first, src, "-") {
            let (inner, used) = prefix(&ts[1..], src)?;
            let span = join(first.span(), inner.span);
            let inner = Box::new(inner);
            let v = if not { V::Not(inner) } else { V::Neg(inner) };
            return Ok((Val { v, span }, used + 1));
        }
    }
    let (mut v, mut used) = primary(ts, src)?;
    while ts.get(used).is_some_and(|t| is_punct(t, src, "."))
        && let Some(name) = ts.get(used + 1).and_then(|t| word(t, src))
    {
        let mut span = join(v.span, ts[used + 1].span());
        used += 2;
        let mut call = None;
        if let Some(Tt::Group(Delim::Paren, inner, s)) = ts.get(used) {
            call = Some(args(inner, src)?);
            span = join(span, *s);
            used += 1;
        }
        v = Val {
            v: V::Method(Box::new(v), name.to_owned(), call),
            span,
        };
    }
    Ok((v, used))
}

/// The arguments of a call group: `name: v` or `v`, comma separated.
pub(crate) fn args(ts: &[Tt<'_>], src: &str) -> Result<Vec<Arg>, Unsup> {
    let mut out = Vec::new();
    for part in split_commas(ts, src) {
        if part.len() > 3
            && matches!(word(&part[0], src), Some("fixed" | "int" | "pct"))
            && is_punct(&part[1], src, "<")
        {
            let span = join(part[0].span(), part[part.len() - 1].span());
            out.push(Arg {
                name: None,
                name_span: None,
                val: Val {
                    v: V::Ty(span.text(src).to_owned()),
                    span,
                },
            });
        } else if part.len() > 2
            && let Some(name) = word(&part[0], src)
            && is_punct(&part[1], src, ":")
        {
            out.push(Arg {
                name: Some(name.to_owned()),
                name_span: Some(part[0].span()),
                val: value(&part[2..], src)?,
            });
        } else {
            out.push(Arg {
                name: None,
                name_span: None,
                val: value(part, src)?,
            });
        }
    }
    Ok(out)
}

/// A dotted path from `ts[0]`: the words and the count of trees used.
fn dotted(ts: &[Tt<'_>], src: &str) -> (Vec<String>, usize) {
    let mut segs = Vec::new();
    let mut i = 0;
    while let Some(w) = ts.get(i).and_then(|t| word(t, src)) {
        segs.push(w.to_owned());
        i += 1;
        if ts.get(i).is_some_and(|t| is_punct(t, src, "."))
            && ts.get(i + 1).and_then(|t| word(t, src)).is_some()
        {
            i += 1;
        } else {
            break;
        }
    }
    (segs, i)
}

/// One value from the front of `ts`: the value and the count of trees used.
#[allow(clippy::too_many_lines)] // one arm per value form
fn primary(ts: &[Tt<'_>], src: &str) -> Result<(Val, usize), Unsup> {
    let Some(first) = ts.first() else {
        return Err(Unsup::item(
            "empty value",
            "a value is missing; this toolchain reads a path, a call, a list or a literal",
        ));
    };
    let span0 = first.span();
    match first {
        Tt::Tok(t) if t.kind == TokenKind::Punct && t.text(src) == ".." => {
            let (segs, used) = dotted(&ts[1..], src);
            if segs.is_empty() {
                return Err(unsupported_at(&ts[1..], src, "a path after `..`"));
            }
            let span = join(span0, ts[used].span());
            Ok((
                Val {
                    v: V::Spread(segs),
                    span,
                },
                used + 1,
            ))
        }
        Tt::Tok(t) if t.kind == TokenKind::Punct && t.text(src) == "." => {
            match ts.get(1).and_then(|t| word(t, src)) {
                Some(w) => Ok((
                    Val {
                        v: V::Dot(w.to_owned()),
                        span: join(span0, ts[1].span()),
                    },
                    2,
                )),
                None => Err(Unsup::new(
                    ".",
                    span0,
                    "a `.` that starts no `.<name>`; this toolchain reads `.<name>` (`.bss`) or a path `a.b`",
                )),
            }
        }
        // `(<v>)`: grouping only.
        Tt::Group(Delim::Paren, inner, s) if !inner.is_empty() => {
            let v = value(inner, src)?;
            Ok((Val { v: v.v, span: *s }, 1))
        }
        Tt::Tok(t) if t.kind == TokenKind::Word => path_form(ts, src),
        Tt::Tok(t) if t.kind == TokenKind::Number => {
            let text = t.text(src);
            let v = if text.bytes().all(|b| b.is_ascii_digit() || b == b'_') {
                V::Int(int(text, 10).ok_or_else(|| too_big(text, span0))?)
            } else {
                V::Qty(text.to_owned())
            };
            Ok((Val { v, span: span0 }, 1))
        }
        Tt::Tok(t) if t.kind == TokenKind::Hex => {
            let text = t.text(src);
            let n = int(&text[2..], 16).ok_or_else(|| too_big(text, span0))?;
            Ok((
                Val {
                    v: V::Int(n),
                    span: span0,
                },
                1,
            ))
        }
        Tt::Tok(t) if t.kind == TokenKind::String => {
            let text = t.text(src);
            let inner = text.strip_prefix('"').and_then(|s| s.strip_suffix('"'));
            match inner {
                Some(s) if !s.contains('\\') => Ok((
                    Val {
                        v: V::Str(s.to_owned()),
                        span: span0,
                    },
                    1,
                )),
                _ => Err(Unsup::new(
                    text,
                    span0,
                    format!("the string {text}: this toolchain reads strings without escapes"),
                )),
            }
        }
        Tt::Group(Delim::Bracket, inner, span) => {
            let mut items = Vec::new();
            for part in split_commas(inner, src) {
                items.push(value(part, src)?);
            }
            Ok((
                Val {
                    v: V::List(items),
                    span: *span,
                },
                1,
            ))
        }
        _ => Err(unsupported_at(
            ts,
            src,
            "a value: a path, a call, `[..]`, a number, a quantity or a string",
        )),
    }
}

/// An integer literal that does not fit 64 bits.
fn too_big(text: &str, at: Span) -> Unsup {
    Unsup::new(
        text,
        at,
        format!("the integer {text}: this toolchain reads integers below 2^64"),
    )
}

/// A word or path, then an optional call group or index group.
fn path_form(ts: &[Tt<'_>], src: &str) -> Result<(Val, usize), Unsup> {
    let (segs, used) = dotted(ts, src);
    let mut span = join(ts[0].span(), ts[used - 1].span());
    match ts.get(used) {
        Some(Tt::Group(Delim::Paren, inner, s)) => {
            span = join(span, *s);
            Ok((
                Val {
                    v: V::Call(segs, args(inner, src)?),
                    span,
                },
                used + 1,
            ))
        }
        Some(Tt::Group(Delim::Bracket, inner, s)) => {
            span = join(span, *s);
            let (lo, hi) = range(inner, src)?;
            Ok((
                Val {
                    v: V::Index(segs, lo, hi),
                    span,
                },
                used + 1,
            ))
        }
        _ => {
            let v = if segs.len() == 1 {
                V::Word(segs.into_iter().next().unwrap_or_default())
            } else {
                V::Path(segs)
            };
            Ok((Val { v, span }, used))
        }
    }
}

/// `<int>..<int>` inside an index group.
fn range(ts: &[Tt<'_>], src: &str) -> Result<(u64, u64), Unsup> {
    let int_of = |t: &Tt<'_>| -> Option<u64> {
        match t {
            Tt::Tok(k) if k.kind == TokenKind::Hex => int(&k.text(src)[2..], 16),
            Tt::Tok(k) if k.kind == TokenKind::Number => int(k.text(src), 10),
            _ => None,
        }
    };
    match ts {
        [a, dots, b] if is_punct(dots, src, "..") => match (int_of(a), int_of(b)) {
            (Some(lo), Some(hi)) => Ok((lo, hi)),
            _ => Err(unsupported_at(ts, src, "an index range `[<int>..<int>]`")),
        },
        _ => Err(unsupported_at(
            ts.get(1..).filter(|r| !r.is_empty()).unwrap_or(ts),
            src,
            "an index range `[<int>..<int>]`",
        )),
    }
}

/// An integer literal in `radix`, `_` digit groups allowed.
fn int(digits: &str, radix: u32) -> Option<u64> {
    let clean: String = digits.chars().filter(|c| *c != '_').collect();
    if clean.is_empty() {
        return None;
    }
    u64::from_str_radix(&clean, radix).ok()
}
