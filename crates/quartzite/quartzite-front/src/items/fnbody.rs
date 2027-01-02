//! The body numbers of a `fn` (decisions N14-Q295 to N14-Q301, N14-L448; spec review D16 to D22).
//!
//! A body number is a mantissa interval, an exact positive rational scale, a dimension, and two
//! bound forms: `U`, linear in the `+/- auto` parameters, and `F`, one exact rational. The typer
//! reads a body with its own small grammar over the item text; a form outside the numeric subset
//! is a skip (the body stays untyped, as before), a rule of D16 to D21 that a body breaks is a
//! user finding, and a form the toolchain does not build yet (D18, D20, D21) is a refusal that
//! names the expression.

// exact arithmetic on a, b, m, s, lo, hi; the typer is one long match per form
#![allow(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::large_enum_variant,
    clippy::needless_pass_by_value
)]

use std::cmp::Ordering;

use regolith_units::{Base, Dim};

use super::rat::{Rat, isqrt};
use crate::types::{
    BodyBound, BodyField, BodySite, FnIr, FnNode, FnOp, FnRound, FnSummary, IrParam, Ratio,
};

// ---------------------------------------------------------------- results

/// A finding of a body: a registered code, the byte range in the file, and plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dg {
    /// The code, `R25009`.
    pub code: &'static str,
    /// The byte range.
    pub at: (usize, usize),
    /// What is wrong, in plain words.
    pub note: String,
    /// The template fields of the registered message, when it has any.
    pub args: Vec<(&'static str, String)>,
    /// The byte range of the first place of a name written twice, when this is that finding.
    pub also: Option<(usize, usize)>,
}

/// A two-word value or a live `.sat`, by byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawSite {
    /// The byte range.
    pub at: (usize, usize),
    /// The expression as written.
    pub text: String,
    /// Interval low end.
    pub lo: i128,
    /// Interval high end.
    pub hi: i128,
    /// Bits of a signed word that hold it.
    pub bits: u32,
}

/// The typed result of one body, byte-ranged.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RawSummary {
    /// The results.
    pub fields: Vec<BodyField>,
    /// The two-word values.
    pub wide: Vec<RawSite>,
    /// The live `.sat` sites.
    pub sats: Vec<RawSite>,
    /// The exact program.
    pub ir: FnIr,
}

impl RawSummary {
    /// The summary with file spans, `at` mapping a byte range to one.
    pub(crate) fn finish(&self, at: &dyn Fn((usize, usize)) -> regolith_diag::Span) -> FnSummary {
        let site = |s: &RawSite| BodySite {
            at: at(s.at),
            text: s.text.clone(),
            lo: s.lo,
            hi: s.hi,
            bits: s.bits,
        };
        FnSummary {
            fields: self.fields.clone(),
            wide: self.wide.iter().map(site).collect(),
            sats: self.sats.iter().map(site).collect(),
            ir: self.ir.clone(),
        }
    }
}

/// The outcome of typing one `fn` item.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FnRun {
    /// The item name.
    pub name: String,
    /// The typed body; `None` when the body was skipped, refused or has a finding.
    pub summary: Option<RawSummary>,
    /// User findings.
    pub diags: Vec<Dg>,
    /// A form that is not built: the byte range and the plain words.
    pub not_built: Option<((usize, usize), String)>,
}

/// How to read a body: concrete inputs turn every interval into a point.
#[derive(Default)]
pub struct Opts<'a> {
    /// One mantissa per scalar input, in parameter order (an array or aggregate is its elements).
    pub inputs: Option<Vec<i128>>,
    /// `sin` (false) and `cos` (true) of a `rot2<u16>` count, as Q15; needed with `inputs`.
    pub kernel: Option<&'a dyn Fn(bool, u16) -> i128>,
}

// ---------------------------------------------------------------- numbers

#[derive(Clone, Debug)]
struct Num {
    lo: i128,
    hi: i128,
    s: Rat,
    dim: Dim,
    u0: Rat,
    up: Vec<Rat>,
    f: Rat,
    /// An exact compile-time constant: `lo == hi`.
    konst: bool,
    /// An untyped literal.
    lit: bool,
    /// A value of a `pct` type: a bare number beside it is `Q25512` (N14-L492).
    pct: bool,
    /// The node of its mantissa; `NO_NODE` for an exact constant, which is made where it is used.
    v: u32,
}

const NO_NODE: u32 = u32::MAX;

#[derive(Clone, Debug)]
struct Irr {
    coef: Rat,
    rad: i128,
}

#[derive(Clone, Debug)]
enum Val {
    N(Num),
    Irr(Irr),
    Angle(i128, i128, u32),
    Agg(Vec<(String, Val)>),
    Arr(Vec<Val>),
}

const I32_LO: i128 = -(1 << 31);
const I32_HI: i128 = (1 << 31) - 1;
const I64_LO: i128 = -(1 << 63);
const I64_HI: i128 = (1 << 63) - 1;

fn bits(lo: i128, hi: i128) -> u32 {
    (1..=127u32)
        .find(|b| lo >= -(1i128 << (b - 1)) && hi < (1i128 << (b - 1)))
        .unwrap_or(128)
}

fn one_word(n: &Num) -> bool {
    n.lo >= I32_LO && n.hi <= I32_HI
}

fn in_i64(lo: i128, hi: i128) -> bool {
    lo >= I64_LO && hi <= I64_HI
}

impl Num {
    fn konst(value: Rat, dim: Dim, lit: bool, np: usize) -> Num {
        Num {
            lo: value.n,
            hi: value.n,
            s: Rat { n: 1, d: value.d },
            dim,
            u0: Rat::ZERO,
            up: vec![Rat::ZERO; np],
            f: Rat::ZERO,
            konst: true,
            lit,
            pct: false,
            v: NO_NODE,
        }
    }

    fn value(&self) -> Option<Rat> {
        Rat::int(self.lo).mul(self.s)
    }

    /// The largest magnitude, in value units.
    fn mag(&self) -> Option<Rat> {
        Rat::int(self.lo.abs().max(self.hi.abs())).mul(self.s)
    }

    fn bound_free(&self) -> bool {
        self.u0.is_zero() && self.up.iter().all(|r| r.is_zero())
    }
}

fn pmap(a: &[Rat], b: &[Rat], f: impl Fn(Rat, Rat) -> Option<Rat>) -> Option<Vec<Rat>> {
    a.iter().zip(b).map(|(x, y)| f(*x, *y)).collect()
}

// ---------------------------------------------------------------- types

#[derive(Clone, Debug)]
struct Leaf {
    /// A `pct` type.
    pct: bool,
    dim: Dim,
    s: Rat,
    lo: i128,
    hi: i128,
}

#[derive(Clone, Debug)]
enum Tp {
    Leaf(Leaf),
    Angle,
    Arr(usize, Box<Tp>),
    Agg(&'static [&'static str], Box<Tp>),
}

fn volt() -> Option<Dim> {
    Dim::base(Base::Kg)
        .mul(&Dim::base(Base::M).pow(2, 1)?)?
        .div(&Dim::base(Base::S).pow(3, 1)?)?
        .div(&Dim::base(Base::A))
}

/// The kind a dimension names in a diagnostic: `A`, `V`, `1`, else its base exponents.
fn dim_text(d: Dim) -> String {
    if d.is_dimensionless() {
        return "1".to_owned();
    }
    if Some(d) == volt() {
        return "V".to_owned();
    }
    if d == Dim::base(Base::A) {
        return "A".to_owned();
    }
    let parts: Vec<String> = [
        (Base::M, "m"),
        (Base::Kg, "kg"),
        (Base::S, "s"),
        (Base::A, "A"),
    ]
    .iter()
    .filter_map(|(b, n)| {
        let (e, q) = d.exponent(*b);
        (e != 0).then(|| {
            if q == 1 {
                format!("{n}^{e}")
            } else {
                format!("{n}^{e}/{q}")
            }
        })
    })
    .collect();
    parts.join("*")
}

/// A scale in a diagnostic: `2^-k` for a power of two, else `n/d`.
fn scale_text(r: Rat) -> String {
    for (num, den) in [(r.n, r.d), (r.d, r.n)] {
        if num == 1 && den > 0 && den & (den - 1) == 0 {
            let k = den.trailing_zeros();
            return if num == r.n {
                format!("2^-{k}")
            } else {
                format!("2^{k}")
            };
        }
    }
    format!("{}/{}", r.n, r.d)
}

fn strip<'a>(t: &'a str, head: &str) -> Option<&'a str> {
    let r = t.strip_prefix(head)?.trim_start().strip_prefix('<')?;
    Some(r.trim_end().strip_suffix('>')?.trim())
}

fn int_range(w: &str) -> Option<(i128, i128)> {
    let (sg, bits) = (w.chars().next()?, w.get(1..)?.parse::<u32>().ok()?);
    if bits == 0 || bits > 64 {
        return None;
    }
    match sg {
        'i' => Some((-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)),
        'u' => Some((0, (1i128 << bits) - 1)),
        _ => None,
    }
}

fn leaf(t: &str) -> Option<Leaf> {
    let t = t.trim();
    if let Some(inner) = strip(t, "fixed") {
        let (w, f) = inner.split_once(',')?;
        // `fixed<int<lo..=hi>, frac: f>` (8.1) is read by the one reader of `body.rs`, so a spelling is read
        // or refused alike in a task and in a `fn`
        let (lo, hi, f) = if let Some((lo, hi)) = int_range(w.trim()) {
            let f = super::body::scale_wide(f)?;
            // signed `n <= W - 1`, unsigned `n <= W` (8.1.1)
            let width = (hi - lo + 1).ilog2() - u32::from(lo < 0);
            if u32::from(f) > width {
                return None;
            }
            (lo, hi, i32::from(f))
        } else {
            let (lo, hi, f) = super::body::fixed_int_read(w, f)?;
            (i128::from(lo), i128::from(hi), i32::from(f))
        };
        return Some(Leaf {
            pct: false,
            dim: Dim::dimensionless(),
            s: Rat::pow2(-f)?,
            lo,
            hi,
        });
    }
    for (unit, dim, mag) in [
        ("A", Some(Dim::base(Base::A)), Rat::ONE),
        ("mA", Some(Dim::base(Base::A)), Rat::new(1, 1000)?),
        ("V", volt(), Rat::ONE),
        ("mV", volt(), Rat::new(1, 1000)?),
    ] {
        if let Some(inner) = strip(t, unit) {
            let mut l = leaf(inner)?;
            l.dim = dim?;
            l.s = l.s.mul(mag)?;
            return Some(l);
        }
    }
    if let super::pct::PctRead::Built(n) = super::pct::read(t) {
        return Some(Leaf {
            pct: true,
            dim: Dim::dimensionless(),
            s: Rat::new(1, 10_i128.pow(u32::from(n.dec)))?,
            lo: i128::from(n.lo),
            hi: i128::from(n.hi),
        });
    }
    if let Some((lo, hi)) = int_range(t) {
        return Some(Leaf {
            pct: false,
            dim: Dim::dimensionless(),
            s: Rat::ONE,
            lo,
            hi,
        });
    }
    None
}

fn tp(t: &str) -> Option<Tp> {
    let t = t.trim();
    if let Some(inner) = strip(t, "rot2") {
        return (inner == "u16").then_some(Tp::Angle);
    }
    if let Some(rest) = t.strip_prefix('[') {
        let (n, rest) = rest.split_once(']')?;
        return Some(Tp::Arr(n.trim().parse().ok()?, Box::new(tp(rest)?)));
    }
    if let Some(inner) = strip(t, "Dq") {
        return Some(Tp::Agg(&["d", "q"], Box::new(tp(inner)?)));
    }
    if let Some(inner) = strip(t, "AlphaBeta") {
        return Some(Tp::Agg(&["alpha", "beta"], Box::new(tp(inner)?)));
    }
    if t == "Duty3" {
        let inner = tp("fixed<i16, frac: 13>")?;
        return Some(Tp::Agg(&["a", "b", "c"], Box::new(inner)));
    }
    leaf(t).map(Tp::Leaf)
}

// ---------------------------------------------------------------- lexer and parser

#[derive(Clone, Debug, PartialEq)]
enum T {
    Id(String),
    /// A number, with the unit glued to it.
    Q(String, String),
    P(char),
}

#[derive(Clone, Debug)]
struct Tok {
    t: T,
    a: usize,
    b: usize,
}

fn lex(s: &str, base: usize) -> Option<Vec<Tok>> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let a = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok {
                t: T::Id(s[a..i].to_owned()),
                a: base + a,
                b: base + i,
            });
        } else if c.is_ascii_digit() {
            let a = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let n = i;
            while i < b.len() && (b[i].is_ascii_alphabetic() || b[i] == b'%') {
                i += 1;
            }
            out.push(Tok {
                t: T::Q(s[a..n].to_owned(), s[n..i].to_owned()),
                a: base + a,
                b: base + i,
            });
        } else if b"(){}[]<>,;:.+-*/=".contains(&c) {
            out.push(Tok {
                t: T::P(c as char),
                a: base + i,
                b: base + i + 1,
            });
            i += 1;
        } else {
            return None;
        }
    }
    Some(out)
}

#[derive(Clone, Debug)]
enum E {
    Lit(String, String),
    Name(String),
    Neg(Box<S>),
    Bin(char, Box<S>, Box<S>),
    Call(String, Vec<(Option<String>, S)>),
    To(Box<S>, String, Vec<String>),
    Field(Box<S>, String),
    At(Box<S>, Box<S>),
}

#[derive(Clone, Debug)]
struct S {
    e: E,
    a: usize,
    b: usize,
}

enum St {
    Let(String, (usize, usize), Option<String>, S),
    Ret(S),
    Tail(S),
}

struct P<'a> {
    toks: Vec<Tok>,
    pos: usize,
    src: &'a str,
    base: usize,
}

impl P<'_> {
    fn peek(&self) -> Option<&T> {
        self.toks.get(self.pos).map(|t| &t.t)
    }

    fn peek_at(&self, k: usize) -> Option<&T> {
        self.toks.get(self.pos + k).map(|t| &t.t)
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(&T::P(c)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn end(&self) -> usize {
        self.toks.get(self.pos.wrapping_sub(1)).map_or(0, |t| t.b)
    }

    fn start(&self) -> usize {
        self.toks.get(self.pos).map_or(0, |t| t.a)
    }

    fn id(&mut self) -> Option<String> {
        if let Some(T::Id(s)) = self.peek() {
            let s = s.clone();
            self.pos += 1;
            Some(s)
        } else {
            None
        }
    }

    fn text(&self, a: usize, b: usize) -> String {
        self.src[a - self.base..b - self.base].trim().to_owned()
    }

    /// The tokens of a type up to a top-level `,`, `)`, `=` or `;`.
    fn ty(&mut self) -> Option<String> {
        let a = self.start();
        let mut d = 0i32;
        while let Some(t) = self.peek() {
            match t {
                T::P('<' | '[') => d += 1,
                T::P('>' | ']') => d -= 1,
                T::P(',' | ')' | '=' | ';') if d == 0 => break,
                _ => {}
            }
            self.pos += 1;
        }
        (self.pos > 0 && self.end() > a).then(|| self.text(a, self.end()))
    }

    fn expr(&mut self) -> Option<S> {
        self.binary(&['+', '-'], Self::term)
    }

    fn term(&mut self) -> Option<S> {
        self.binary(&['*', '/'], Self::unary)
    }

    /// A left-associative chain of `next` operands joined by one of `ops`.
    fn binary(&mut self, ops: &[char], next: fn(&mut Self) -> Option<S>) -> Option<S> {
        let mut l = next(self)?;
        while let Some(&T::P(c)) = self.peek() {
            if !ops.contains(&c) {
                break;
            }
            self.pos += 1;
            let r = next(self)?;
            let (a, b) = (l.a, r.b);
            l = S {
                e: E::Bin(c, Box::new(l), Box::new(r)),
                a,
                b,
            };
        }
        Some(l)
    }

    fn unary(&mut self) -> Option<S> {
        if self.peek() == Some(&T::P('-')) {
            let a = self.start();
            self.pos += 1;
            let x = self.unary()?;
            let b = x.b;
            return Some(S {
                e: E::Neg(Box::new(x)),
                a,
                b,
            });
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Option<S> {
        let mut x = self.primary()?;
        loop {
            if self.eat('.') {
                let name = self.id()?;
                if name == "to" && self.eat('(') {
                    let t = self.ty()?;
                    let mut words = Vec::new();
                    while self.eat(',') {
                        if !self.eat('.') {
                            return None;
                        }
                        words.push(self.id()?);
                    }
                    if !self.eat(')') {
                        return None;
                    }
                    let (a, b) = (x.a, self.end());
                    x = S {
                        e: E::To(Box::new(x), t, words),
                        a,
                        b,
                    };
                } else if self.peek() == Some(&T::P('(')) {
                    return None;
                } else {
                    let (a, b) = (x.a, self.end());
                    x = S {
                        e: E::Field(Box::new(x), name),
                        a,
                        b,
                    };
                }
            } else if self.eat('[') {
                let i = self.expr()?;
                if !self.eat(']') {
                    return None;
                }
                let (a, b) = (x.a, self.end());
                x = S {
                    e: E::At(Box::new(x), Box::new(i)),
                    a,
                    b,
                };
            } else {
                return Some(x);
            }
        }
    }

    fn primary(&mut self) -> Option<S> {
        let a = self.start();
        match self.peek()?.clone() {
            T::Q(n, u) => {
                self.pos += 1;
                Some(S {
                    e: E::Lit(n, u),
                    a,
                    b: self.end(),
                })
            }
            T::P('(') => {
                self.pos += 1;
                let mut x = self.expr()?;
                if !self.eat(')') {
                    return None;
                }
                x.a = a;
                x.b = self.end();
                Some(x)
            }
            T::Id(name) => {
                self.pos += 1;
                if self.eat('(') {
                    let mut args = Vec::new();
                    while !self.eat(')') {
                        if !args.is_empty() && !self.eat(',') {
                            return None;
                        }
                        let named = matches!(self.peek(), Some(T::Id(_)))
                            && self.peek_at(1) == Some(&T::P(':'));
                        let label = if named {
                            let l = self.id()?;
                            self.pos += 1;
                            Some(l)
                        } else {
                            None
                        };
                        args.push((label, self.expr()?));
                    }
                    Some(S {
                        e: E::Call(name, args),
                        a,
                        b: self.end(),
                    })
                } else {
                    Some(S {
                        e: E::Name(name),
                        a,
                        b: self.end(),
                    })
                }
            }
            T::P(_) => None,
        }
    }

    fn stmts(&mut self) -> Option<Vec<St>> {
        let mut out = Vec::new();
        while self.peek().is_some() {
            if let Some(T::Id(k)) = self.peek().cloned() {
                if k == "let" {
                    self.pos += 1;
                    let at = self.toks.get(self.pos).map(|t| (t.a, t.b))?;
                    let name = self.id()?;
                    let ann = if self.eat(':') {
                        Some(self.ty()?)
                    } else {
                        None
                    };
                    if !self.eat('=') {
                        return None;
                    }
                    let v = self.expr()?;
                    if !self.eat(';') {
                        return None;
                    }
                    out.push(St::Let(name, at, ann, v));
                    continue;
                }
                if k == "return" {
                    self.pos += 1;
                    let v = self.expr()?;
                    if !self.eat(';') {
                        return None;
                    }
                    out.push(St::Ret(v));
                    continue;
                }
            }
            let v = self.expr()?;
            self.eat(';');
            out.push(St::Tail(v));
        }
        Some(out)
    }
}

// ---------------------------------------------------------------- the typer

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rm {
    Floor,
    Ceil,
    Trunc,
    Round,
    RoundEven,
}

impl Rm {
    fn of(w: &str) -> Option<Rm> {
        const WORDS: [(&str, Rm); 5] = [
            ("floor", Rm::Floor),
            ("ceil", Rm::Ceil),
            ("trunc", Rm::Trunc),
            ("round", Rm::Round),
            ("round_even", Rm::RoundEven),
        ];
        WORDS.iter().find(|(k, _)| *k == w).map(|(_, m)| *m)
    }

    /// The rounding as the exported word.
    // frob:accept DUP002 because="a one-to-one map of the five rounding variants onto the exported enum; the arms match in shape only; drop when frob ~ZQQAAW6 ships"
    fn word(self) -> FnRound {
        match self {
            Rm::Floor => FnRound::Floor,
            Rm::Ceil => FnRound::Ceil,
            Rm::Trunc => FnRound::Trunc,
            Rm::Round => FnRound::Round,
            Rm::RoundEven => FnRound::RoundEven,
        }
    }

    /// The error one rounding adds, in least significant bits.
    fn err(self) -> Rat {
        match self {
            Rm::Round | Rm::RoundEven => Rat { n: 1, d: 2 },
            _ => Rat::ONE,
        }
    }

    /// `m / b` under the word, `b > 0`.
    fn div(self, m: i128, b: i128) -> i128 {
        match self {
            Rm::Floor => m.div_euclid(b),
            Rm::Ceil => -(-m).div_euclid(b),
            Rm::Trunc => m / b,
            Rm::Round => {
                if m >= 0 {
                    (2 * m + b).div_euclid(2 * b)
                } else {
                    -((-2 * m + b).div_euclid(2 * b))
                }
            }
            Rm::RoundEven => {
                let q = m.div_euclid(b);
                match (2 * (m - q * b)).cmp(&b) {
                    Ordering::Less => q,
                    Ordering::Greater => q + 1,
                    Ordering::Equal => q + (q & 1),
                }
            }
        }
    }
}

enum Fail {
    Skip,
    Stop,
}

type R<T> = Result<T, Fail>;

struct Ty<'a> {
    src: &'a str,
    base: usize,
    np: usize,
    env: Vec<(String, Val)>,
    consts: &'a [(String, Val)],
    opts: &'a Opts<'a>,
    diags: Vec<Dg>,
    nb: Option<((usize, usize), String)>,
    wide: Vec<RawSite>,
    sats: Vec<RawSite>,
    /// The program, node by node.
    ir: Vec<FnNode>,
    /// The node of each stored result.
    res: Vec<u32>,
}

/// Typing of one item's text: the constants it can see and the findings.
#[derive(Default)]
pub(crate) struct Ctx {
    consts: Vec<(String, Val)>,
}

impl Ty<'_> {
    /// Push a node with the interval its result lies in.
    fn node(&mut self, op: FnOp, lo: i128, hi: i128) -> u32 {
        self.ir.push(FnNode { op, lo, hi });
        u32::try_from(self.ir.len() - 1).unwrap_or(NO_NODE - 1)
    }

    /// The node of a mantissa: its own, or a `Const` for an exact constant.
    fn nid(&mut self, n: &Num) -> u32 {
        if n.konst || n.v == NO_NODE {
            self.node(FnOp::Const(n.lo), n.lo, n.lo)
        } else {
            n.v
        }
    }

    fn dg(&mut self, code: &'static str, s: &S, note: String) -> Fail {
        self.diags.push(Dg {
            code,
            at: (s.a, s.b),
            note,
            args: Vec::new(),
            also: None,
        });
        Fail::Stop
    }

    fn dg_args(&mut self, code: &'static str, s: &S, args: Vec<(&'static str, String)>) -> Fail {
        self.diags.push(Dg {
            code,
            at: (s.a, s.b),
            note: String::new(),
            args,
            also: None,
        });
        Fail::Stop
    }

    fn not_built(&mut self, s: &S, note: String) -> Fail {
        self.nb = Some(((s.a, s.b), note));
        Fail::Stop
    }

    /// `Q25517 pct_form_not_built` for a decimal-scale form that is not built (N14-L642).
    fn pct_refused(&mut self, s: &S, what: &str) -> Fail {
        self.dg(
            "Q25517",
            s,
            format!(
                "{what} is not built; write `.sat` or a rounding word (`.floor`, `.ceil`, `.round`) \
                 on a source that fits the target"
            ),
        )
    }

    /// `.trunc` of a source whose mantissa can be negative into a decimal scale: the front has no
    /// toward-zero division, and a floor would change the value (N14-L642).
    fn trunc_negative(&mut self, s: &S) -> Fail {
        self.pct_refused(
            s,
            "`.trunc` of a possibly negative value into a decimal scale",
        )
    }

    fn text(&self, s: &S) -> String {
        self.src[s.a - self.base..s.b - self.base].trim().to_owned()
    }

    fn over(&mut self, s: &S) -> Fail {
        let t = self.text(s);
        self.dg(
            "R25101",
            s,
            format!("`{t}` is an exact intermediate wider than 64 bits"),
        )
    }

    fn word(&mut self, n: &Num, s: &S, why: &str) -> R<()> {
        if one_word(n) {
            return Ok(());
        }
        let t = self.text(s);
        Err(self.not_built(
            s,
            format!(
                "`{t}` is {}..={} ({} bit, two words) and {why}; a two-word value is built only in \
                 the accumulate form `(t1 +/- .. +/- tn).to(T, rounding)`",
                n.lo,
                n.hi,
                bits(n.lo, n.hi)
            ),
        ))
    }

    fn checked(&mut self, n: Num, s: &S) -> R<Num> {
        if in_i64(n.lo, n.hi) {
            Ok(n)
        } else {
            Err(self.over(s))
        }
    }

    fn num(&mut self, v: Val, s: &S) -> R<Num> {
        match v {
            Val::N(n) => Ok(n),
            Val::Irr(_) => {
                let t = self.text(s);
                Err(self.dg(
                    "R25009",
                    s,
                    format!(
                        "`{t}` is not an exact constant and meets runtime arithmetic; it enters \
                         only through `.to(T, <rounding>)`"
                    ),
                ))
            }
            _ => Err(Fail::Skip),
        }
    }

    fn lit(&self, n: &str, u: &str, s: &S) -> R<Val> {
        let _ = s;
        let (ip, fp) = n.split_once('.').unwrap_or((n, ""));
        let digits: i128 = format!("{ip}{fp}").parse().map_err(|_| Fail::Skip)?;
        let den = 10i128
            .checked_pow(u32::try_from(fp.len()).map_err(|_| Fail::Skip)?)
            .ok_or(Fail::Skip)?;
        let v = Rat::new(digits, den).ok_or(Fail::Skip)?;
        if u.is_empty() {
            return Ok(Val::N(Num::konst(v, Dim::dimensionless(), true, self.np)));
        }
        let (dim, mag) = match u {
            "A" => (Dim::base(Base::A), Rat::ONE),
            "mA" => (Dim::base(Base::A), Rat::new(1, 1000).ok_or(Fail::Skip)?),
            "V" => (volt().ok_or(Fail::Skip)?, Rat::ONE),
            "mV" => (
                volt().ok_or(Fail::Skip)?,
                Rat::new(1, 1000).ok_or(Fail::Skip)?,
            ),
            // `37.5%` is the exact constant 3/8 of one; its written places do not change its value
            "%" => (Dim::dimensionless(), Rat::new(1, 100).ok_or(Fail::Skip)?),
            _ => return Err(Fail::Skip),
        };
        Ok(Val::N(Num::konst(
            v.mul(mag).ok_or(Fail::Skip)?,
            dim,
            false,
            self.np,
        )))
    }

    fn eval(&mut self, s: &S) -> R<Val> {
        match &s.e {
            E::Lit(n, u) => self.lit(n, u, s),
            E::Name(n) => {
                let mut v = self
                    .env
                    .iter()
                    .rev()
                    .find(|(k, _)| k == n)
                    .or_else(|| self.consts.iter().find(|(k, _)| k == n))
                    .map(|(_, v)| v.clone())
                    .ok_or(Fail::Skip)?;
                if let Val::N(x) = &mut v {
                    x.up.resize(self.np, Rat::ZERO);
                }
                Ok(v)
            }
            E::Neg(x) => {
                let v = self.eval(x)?;
                match v {
                    Val::Irr(i) => Ok(Val::Irr(Irr {
                        coef: i.coef.neg(),
                        rad: i.rad,
                    })),
                    v => {
                        let mut n = self.num(v, x)?;
                        (n.lo, n.hi) = (-n.hi, -n.lo);
                        if !n.konst {
                            let a = self.nid(&n);
                            n.v = self.node(FnOp::Neg(a), n.lo, n.hi);
                        }
                        Ok(Val::N(n))
                    }
                }
            }
            E::Bin(op, l, r) => {
                let (a, b) = (self.eval(l)?, self.eval(r)?);
                self.bin(*op, a, b, s, l, r)
            }
            E::Call(name, args) => self.call(name, args, s),
            E::To(x, t, words) => self.to(x, t, words, s),
            E::Field(x, f) => match self.eval(x)? {
                Val::Agg(fs) => fs
                    .into_iter()
                    .find(|(k, _)| k == f)
                    .map(|(_, v)| v)
                    .ok_or(Fail::Skip),
                _ => Err(Fail::Skip),
            },
            E::At(x, i) => {
                let Val::Arr(es) = self.eval(x)? else {
                    return Err(Fail::Skip);
                };
                let iv = self.eval(i)?;
                let Val::N(k) = iv else {
                    return Err(Fail::Skip);
                };
                if !k.konst || !k.s.is_int() || k.s.n != 1 {
                    let t = self.text(i);
                    return Err(self.not_built(
                        s,
                        format!(
                            "the index `{t}` is not a constant; a body builds a constant index only"
                        ),
                    ));
                }
                let n = es.len();
                if let Some(v) = usize::try_from(k.lo).ok().and_then(|k| es.get(k)) {
                    Ok(v.clone())
                } else {
                    let a = self.text(x);
                    Err(self.dg_args(
                        "Q45302",
                        i,
                        vec![
                            ("i", self.text(i)),
                            ("lo", k.lo.to_string()),
                            ("hi", k.hi.to_string()),
                            ("n", n.to_string()),
                            ("a", a),
                        ],
                    ))
                }
            }
        }
    }

    fn bin(&mut self, op: char, a: Val, b: Val, s: &S, ls: &S, rs: &S) -> R<Val> {
        if let (Val::Irr(_), _) | (_, Val::Irr(_)) = (&a, &b) {
            return self.irr_bin(op, a, b, s, ls, rs);
        }
        let (x, y) = (self.num(a, ls)?, self.num(b, rs)?);
        match op {
            '+' | '-' => self.addsub(x, y, op == '-', s).map(Val::N),
            '*' => self.mul(&x, &y, s, ls, rs).map(Val::N),
            _ => self.div(x, y, s, ls, rs),
        }
    }

    fn irr_bin(&mut self, op: char, a: Val, b: Val, s: &S, ls: &S, rs: &S) -> R<Val> {
        let rat = |v: &Val| match v {
            Val::N(n) if n.konst && n.dim == Dim::dimensionless() => n.value(),
            _ => None,
        };
        let bad = |t: &mut Self| {
            let (l, r) = (t.text(ls), t.text(rs));
            let which = if matches!(a, Val::Irr(_)) { ls } else { rs };
            let _ = (l, r);
            let w = t.text(which);
            t.dg(
                "R25009",
                which,
                format!(
                    "`{w}` is not an exact constant and meets runtime arithmetic or a divisor; \
                     it enters only through `.to(T, <rounding>)`"
                ),
            )
        };
        let _ = s;
        let mk = |coef: Option<Rat>, rad: i128| -> R<Val> {
            Ok(Val::Irr(Irr {
                coef: coef.ok_or(Fail::Skip)?,
                rad,
            }))
        };
        match (&a, &b, op) {
            (Val::Irr(i), v, '*') | (v, Val::Irr(i), '*') => match rat(v) {
                Some(r) => mk(i.coef.mul(r), i.rad),
                None => Err(bad(self)),
            },
            (Val::Irr(i), v, '/') => match rat(v) {
                Some(r) if !r.is_zero() => mk(i.coef.div(r), i.rad),
                Some(_) => Err(self.dg("Q45301", rs, "the divisor is the constant 0".to_owned())),
                None => Err(bad(self)),
            },
            (v, Val::Irr(i), '/') => match rat(v) {
                Some(r) => mk(r.div(i.coef.mul(Rat::int(i.rad)).ok_or(Fail::Skip)?), i.rad),
                None => Err(bad(self)),
            },
            _ => Err(bad(self)),
        }
    }

    fn addsub(&mut self, a: Num, b: Num, sub: bool, s: &S) -> R<Num> {
        if a.dim != b.dim {
            let lit_vs_q = |l: &Num, q: &Num| l.lit && q.dim != Dim::dimensionless();
            let t = self.text(s);
            let (la, lb) = (dim_text(a.dim), dim_text(b.dim));
            return Err(if lit_vs_q(&a, &b) || lit_vs_q(&b, &a) {
                let (lit, unit) = if a.lit { (&a, &lb) } else { (&b, &la) };
                let v = lit
                    .value()
                    .filter(|r| r.d == 1)
                    .map_or_else(|| "<number>".to_owned(), |r| r.n.to_string());
                self.dg(
                    "R25201",
                    s,
                    format!(
                        "a bare literal in `{t}` has no unit where a quantity is expected; \
                         write `{v}{unit}`"
                    ),
                )
            } else {
                self.dg(
                    "R25301",
                    s,
                    format!("the operands of `{t}` have different dimensions: `{la}` and `{lb}`"),
                )
            });
        }
        if (a.pct && b.lit && b.konst) || (b.pct && a.lit && a.konst) {
            return Err(self.bare_pct(s));
        }
        let (a, b) = if a.konst && b.konst {
            let v = if sub {
                a.value().and_then(|x| b.value().and_then(|y| x.minus(y)))
            } else {
                a.value().and_then(|x| b.value().and_then(|y| x.add(y)))
            };
            let k = Num::konst(v.ok_or(Fail::Skip)?, a.dim, a.lit && b.lit, self.np);
            return Ok(k);
        } else if a.konst {
            (self.at_scale(&a, b.s, s)?, b)
        } else if b.konst {
            let bb = self.at_scale(&b, a.s, s)?;
            (a, bb)
        } else {
            (a, b)
        };
        if a.s != b.s {
            let t = self.text(s);
            return Err(self.dg(
                "Q25505",
                s,
                format!(
                    "the operands of `{t}` are at different scales; write `.to(T)` on one so \
                     both are at one scale"
                ),
            ));
        }
        let (lo, hi) = if sub {
            (a.lo - b.hi, a.hi - b.lo)
        } else {
            (a.lo + b.lo, a.hi + b.hi)
        };
        let r = Num {
            lo,
            hi,
            s: a.s,
            dim: a.dim,
            u0: a.u0.add(b.u0).ok_or(Fail::Skip)?,
            up: pmap(&a.up, &b.up, Rat::add).ok_or(Fail::Skip)?,
            f: a.f.add(b.f).ok_or(Fail::Skip)?,
            konst: false,
            lit: false,
            pct: a.pct || b.pct,
            v: NO_NODE,
        };
        let mut r = self.checked(r, s)?;
        let (x, y) = (self.nid(&a), self.nid(&b));
        let op = if sub {
            FnOp::Sub(x, y)
        } else {
            FnOp::Add(x, y)
        };
        r.v = self.node(op, r.lo, r.hi);
        Ok(r)
    }

    /// The constant `c` read at scale `s0`: exact there, else `R25009`.
    /// `Q25512 percent_sign_missing`: a bare number beside a `pct` value.
    fn bare_pct(&mut self, s: &S) -> Fail {
        let t = self.text(s);
        self.dg(
            "Q25512",
            s,
            format!("`{t}` has a bare number beside a `pct` value; write it with `%` (for example `37.5%`)"),
        )
    }

    fn at_scale(&mut self, c: &Num, s0: Rat, s: &S) -> R<Num> {
        let m = c.value().and_then(|v| v.div(s0)).filter(|m| m.is_int());
        if let Some(m) = m {
            Ok(Num {
                lo: m.n,
                hi: m.n,
                s: s0,
                konst: true,
                ..c.clone()
            })
        } else {
            let t = self.text(s);
            Err(self.dg(
                "R25009",
                s,
                format!(
                    "the constant in `{t}` is not exact at the scale of the other operand; \
                     write it with `.to(T, <rounding>)`"
                ),
            ))
        }
    }

    fn mul(&mut self, x: &Num, y: &Num, s: &S, ls: &S, rs: &S) -> R<Num> {
        self.word(x, ls, "is an operand of `*`")?;
        self.word(y, rs, "is an operand of `*`")?;
        let nz = |n: &Num| !n.bound_free();
        if nz(x) && nz(y) {
            let t = self.text(s);
            return Err(self.not_built(
                s,
                format!("`{t}` multiplies two values that both carry `+/- auto`; the bound is not linear"),
            ));
        }
        let ps = [x.lo * y.lo, x.lo * y.hi, x.hi * y.lo, x.hi * y.hi];
        let (lo, hi) = (
            ps.iter().copied().min().unwrap_or(0),
            ps.iter().copied().max().unwrap_or(0),
        );
        let (xm, ym) = (x.mag().ok_or(Fail::Skip)?, y.mag().ok_or(Fail::Skip)?);
        let ky = ym.add(y.f).ok_or(Fail::Skip)?;
        let kx = xm.add(x.f).ok_or(Fail::Skip)?;
        let sc = |a: &Num, k: Rat, b: &Num| -> Option<(Rat, Vec<Rat>)> {
            let _ = b;
            Some((
                a.u0.mul(k)?,
                a.up.iter().map(|r| r.mul(k)).collect::<Option<Vec<_>>>()?,
            ))
        };
        let (ux0, uxp) = sc(x, ky, y).ok_or(Fail::Skip)?;
        let (uy0, uyp) = sc(y, kx, x).ok_or(Fail::Skip)?;
        let f = xm
            .mul(y.f)
            .and_then(|a| ky.mul(x.f).and_then(|b| a.add(b)))
            .ok_or(Fail::Skip)?;
        let r = Num {
            lo,
            hi,
            s: x.s.mul(y.s).ok_or(Fail::Skip)?,
            dim: x.dim.mul(&y.dim).ok_or(Fail::Skip)?,
            u0: ux0.add(uy0).ok_or(Fail::Skip)?,
            up: pmap(&uxp, &uyp, Rat::add).ok_or(Fail::Skip)?,
            f,
            konst: x.konst && y.konst,
            lit: x.lit && y.lit,
            pct: false,
            v: NO_NODE,
        };
        let mut r = self.checked(r, s)?;
        if !r.konst {
            let (a, b) = (self.nid(x), self.nid(y));
            r.v = self.node(FnOp::Mul(a, b), r.lo, r.hi);
        }
        Ok(r)
    }

    fn div(&mut self, x: Num, y: Num, s: &S, ls: &S, rs: &S) -> R<Val> {
        let _ = ls;
        if !y.konst {
            let t = self.text(rs);
            return Err(self.dg(
                "Q25304",
                s,
                format!(
                    "`/` by the runtime value `{t}`; write `a.div(b, <rounding>, to: T)` or one of \
                     `/_ /^ /~`"
                ),
            ));
        }
        let c = y.value().ok_or(Fail::Skip)?;
        if c.is_zero() {
            let t = self.text(rs);
            return Err(self.dg("Q45301", rs, format!("the divisor `{t}` is the constant 0")));
        }
        let dim = x.dim.div(&y.dim).ok_or(Fail::Skip)?;
        if x.konst {
            let v = x.value().and_then(|v| v.div(c)).ok_or(Fail::Skip)?;
            let mut k = Num::konst(v, dim, x.lit && y.lit, self.np);
            k.f = Rat::ZERO;
            return Ok(Val::N(k));
        }
        // runtime dividend, exact constant c = a/b: mantissa times b (and the sign), scale over |a|
        let (a, b) = (c.n, c.d);
        let m = if a < 0 { -b } else { b };
        let (lo, hi) = if m < 0 {
            (x.hi.checked_mul(m), x.lo.checked_mul(m))
        } else {
            (x.lo.checked_mul(m), x.hi.checked_mul(m))
        };
        let (Some(lo), Some(hi)) = (lo, hi) else {
            return Err(self.over(s));
        };
        let k = Rat::int(a.abs());
        let sc = |r: Rat| r.div(k).ok_or(Fail::Skip);
        let r = Num {
            lo,
            hi,
            s: x.s.div(k).ok_or(Fail::Skip)?,
            dim,
            u0: sc(x.u0)?,
            up: x.up.iter().map(|r| sc(*r)).collect::<R<Vec<_>>>()?,
            f: sc(x.f)?,
            konst: false,
            lit: false,
            pct: false,
            v: x.v,
        };
        let mut r = self.checked(r, s)?;
        if m != 1 {
            let a = self.nid(&x);
            let k = self.node(FnOp::Const(m), m, m);
            r.v = self.node(FnOp::Mul(a, k), r.lo, r.hi);
        }
        Ok(Val::N(r))
    }

    fn call(&mut self, name: &str, args: &[(Option<String>, S)], s: &S) -> R<Val> {
        match name {
            "sqrt" => {
                let [(None, a)] = args else {
                    return Err(Fail::Skip);
                };
                let Val::N(n) = self.eval(a)? else {
                    return Err(Fail::Skip);
                };
                let v = n.value().filter(|v| n.konst && v.n > 0).ok_or(Fail::Skip)?;
                if n.dim != Dim::dimensionless() {
                    return Err(Fail::Skip);
                }
                // sqrt(p/q) = sqrt(p q) / q
                let pq = v.n.checked_mul(v.d).ok_or(Fail::Skip)?;
                let root = isqrt(pq);
                let coef = Rat::new(1, v.d).ok_or(Fail::Skip)?;
                if root * root == pq {
                    let r = Rat::int(root).mul(coef).ok_or(Fail::Skip)?;
                    return Ok(Val::N(Num::konst(r, Dim::dimensionless(), false, self.np)));
                }
                Ok(Val::Irr(Irr { coef, rad: pq }))
            }
            "sin" | "cos" => {
                let [(None, a)] = args else {
                    return Err(Fail::Skip);
                };
                let Val::Angle(lo, hi, an) = self.eval(a)? else {
                    let t = self.text(a);
                    return Err(self.dg(
                        "R25301",
                        a,
                        format!("`{t}` is not an angle; `{name}` takes a `rot2<u16>`"),
                    ));
                };
                let (l, h) = match (self.opts.kernel, lo == hi) {
                    (Some(k), true) => {
                        let t = u16::try_from(lo).map_err(|_| Fail::Skip)?;
                        let v = k(name == "cos", t);
                        (v, v)
                    }
                    _ => (-32768, 32768),
                };
                let op = if name == "cos" {
                    FnOp::Cos(an)
                } else {
                    FnOp::Sin(an)
                };
                let v = self.node(op, l, h);
                Ok(Val::N(Num {
                    lo: l,
                    hi: h,
                    s: Rat::pow2(-15).ok_or(Fail::Skip)?,
                    dim: Dim::dimensionless(),
                    u0: Rat::ZERO,
                    up: vec![Rat::ZERO; self.np],
                    f: Rat::pow2(-14).ok_or(Fail::Skip)?,
                    konst: false,
                    lit: false,
                    pct: false,
                    v,
                }))
            }
            "max" | "min" => self.minmax(name == "max", args, s),
            "Dq" | "AlphaBeta" | "Duty3" => {
                let mut fs = Vec::new();
                for (l, a) in args {
                    let v = self.eval(a)?;
                    fs.push((l.clone().ok_or(Fail::Skip)?, v));
                }
                Ok(Val::Agg(fs))
            }
            _ => Err(Fail::Skip),
        }
    }

    fn minmax(&mut self, is_max: bool, args: &[(Option<String>, S)], s: &S) -> R<Val> {
        if args.len() < 2 || args.iter().any(|(l, _)| l.is_some()) {
            return Err(Fail::Skip);
        }
        let mut ns = Vec::new();
        for (_, a) in args {
            let v = self.eval(a)?;
            let n = self.num(v, a)?;
            self.word(&n, a, "is an operand of `min`/`max`")?;
            ns.push((n, a));
        }
        let first = ns.iter().find(|(n, _)| !n.konst).map(|(n, _)| n.clone());
        let Some(first) = first else {
            return Err(Fail::Skip);
        };
        let mut acc: Option<Num> = None;
        for (n, a) in ns {
            let n = if n.konst && n.dim == first.dim {
                self.at_scale(&n, first.s, a)?
            } else {
                n
            };
            if n.dim != first.dim {
                let t = self.text(s);
                let (lf, ln) = (dim_text(first.dim), dim_text(n.dim));
                return Err(self.dg(
                    "R25301",
                    s,
                    format!("the operands of `{t}` have different dimensions: `{lf}` and `{ln}`"),
                ));
            }
            if n.s != first.s {
                let t = self.text(s);
                return Err(self.dg(
                    "Q25505",
                    s,
                    format!("the operands of `{t}` are at different scales"),
                ));
            }
            acc = Some(match acc {
                None => n,
                Some(p) => {
                    let pick = |a: i128, b: i128| if is_max { a.max(b) } else { a.min(b) };
                    let (lo, hi) = (pick(p.lo, n.lo), pick(p.hi, n.hi));
                    let (x, y) = (self.nid(&p), self.nid(&n));
                    let v = self.node(
                        if is_max {
                            FnOp::Max(x, y)
                        } else {
                            FnOp::Min(x, y)
                        },
                        lo,
                        hi,
                    );
                    Num {
                        lo,
                        hi,
                        u0: p.u0.max(n.u0),
                        up: pmap(&p.up, &n.up, |a, b| Some(a.max(b))).ok_or(Fail::Skip)?,
                        f: p.f.max(n.f),
                        konst: false,
                        lit: false,
                        v,
                        ..p
                    }
                }
            });
        }
        acc.map(Val::N).ok_or(Fail::Skip)
    }

    fn to(&mut self, x: &S, t: &str, words: &[String], s: &S) -> R<Val> {
        let Some(Tp::Leaf(tl)) = tp(t) else {
            return Err(Fail::Skip);
        };
        let (mut rm, mut sat, mut wrap) = (None, false, false);
        // `.trap` and `.check` are range words a pct refuses by name (N14-L771)
        let mut other_range = None;
        for w in words {
            if w == "sat" {
                sat = true;
            } else if w == "wrap" {
                wrap = true;
            } else if w == "trap" || w == "check" {
                other_range = Some(w.as_str());
            } else if let Some(r) = Rm::of(w) {
                rm = Some(r);
            } else {
                return Err(Fail::Skip);
            }
        }
        let v = self.eval(x)?;
        let from_pct = matches!(&v, Val::N(n) if n.pct);
        if let Some(w) = other_range {
            if tl.pct || from_pct {
                return Err(self.pct_refused(s, &format!("`.{w}` on or from a decimal scale")));
            }
            return Err(Fail::Skip);
        }
        if wrap {
            // `.wrap` on or from a decimal scale, any pair: refused by name (N14-L642); a binary
            // `.wrap` stays untyped here as before
            if tl.pct || from_pct {
                return Err(self.pct_refused(s, "`.wrap` on or from a decimal scale"));
            }
            return Err(Fail::Skip);
        }
        let mut node = NO_NODE;
        let (lo, hi, f, base) = match v {
            Val::Irr(i) => {
                if tl.pct && rm == Some(Rm::Trunc) && i.coef.n < 0 {
                    return Err(self.trunc_negative(s));
                }
                if tl.dim != Dim::dimensionless() {
                    return Err(self.dg(
                        "R25301",
                        s,
                        "a pure number reaches a quantity type".to_owned(),
                    ));
                }
                let Some(rm) = rm else {
                    let w = self.text(x);
                    return Err(self.dg(
                        "R25009",
                        x,
                        format!("`{w}` is not an exact constant; write `.to(T, <rounding>)`"),
                    ));
                };
                let k = irr_round(&i, tl.s, rm).ok_or(Fail::Skip)?;
                let f = rm.err().mul(tl.s).ok_or(Fail::Skip)?;
                let base = Num::konst(Rat::ZERO, Dim::dimensionless(), false, self.np);
                (
                    k,
                    k,
                    f,
                    Num {
                        konst: true,
                        ..base
                    },
                )
            }
            v => {
                let n = self.num(v, x)?;
                if tl.pct && n.lit && n.konst {
                    return Err(self.bare_pct(x));
                }
                if n.dim != tl.dim {
                    let t = self.text(x);
                    return Err(self.dg(
                        "R25301",
                        s,
                        format!("`{t}` does not have the dimension of the target type"),
                    ));
                }
                if tl.pct && rm == Some(Rm::Trunc) && n.lo < 0 {
                    return Err(self.trunc_negative(s));
                }
                let ratio = n.s.div(tl.s).ok_or(Fail::Skip)?;
                let (a, b) = (ratio.n, ratio.d);
                let pow2 = b & (b - 1) == 0;
                if !one_word(&n) {
                    let tx = self.text(x);
                    if !pow2 {
                        return Err(self.not_built(
                            s,
                            format!(
                                "`{tx}` is {}..={} (two words) and its conversion divides by {b}; \
                                 a two-word dividend needs a power-of-two ratio",
                                n.lo, n.hi
                            ),
                        ));
                    }
                    self.wide.push(RawSite {
                        at: (x.a, x.b),
                        text: tx,
                        lo: n.lo,
                        hi: n.hi,
                        bits: bits(n.lo, n.hi),
                    });
                }
                let (Some(l), Some(h)) = (n.lo.checked_mul(a), n.hi.checked_mul(a)) else {
                    return Err(self.over(x));
                };
                if !pow2 && (l < I32_LO || h > I32_HI) {
                    let tx = self.text(x);
                    return Err(self.not_built(
                        s,
                        format!(
                            "`{tx}` times {a} is {l}..={h}, over one word, and the conversion divides by {b}"
                        ),
                    ));
                }
                if !in_i64(l, h) {
                    return Err(self.over(x));
                }
                if !n.konst {
                    node = self.nid(&n);
                    if a != 1 {
                        let k = self.node(FnOp::Const(a), a, a);
                        node = self.node(FnOp::Mul(node, k), l, h);
                    }
                }
                if b == 1 {
                    (l, h, n.f, n)
                } else {
                    let Some(rm) = rm else {
                        let tx = self.text(x);
                        return Err(self.dg(
                            "R25009",
                            s,
                            format!(
                                "`{tx}` is finer than the target by {a}/{b} and no rounding word \
                                 is written; add `.round`, `.floor`, `.ceil` or `.trunc`"
                            ),
                        ));
                    };
                    let f =
                        n.f.add(rm.err().mul(tl.s).ok_or(Fail::Skip)?)
                            .ok_or(Fail::Skip)?;
                    let (rl, rh) = (rm.div(l, b), rm.div(h, b));
                    if !n.konst {
                        node = self.node(
                            FnOp::RoundDiv {
                                x: node,
                                by: b,
                                mode: rm.word(),
                            },
                            rl,
                            rh,
                        );
                    }
                    (rl, rh, f, n)
                }
            }
        };
        let (mut lo, mut hi) = (lo, hi);
        if lo < tl.lo || hi > tl.hi {
            if !sat {
                let tx = self.text(s);
                return Err(self.dg(
                    "R25001",
                    s,
                    format!(
                        "`{tx}` is {lo}..={hi} and the type holds {}..={}; write `.sat` or widen \
                         the type",
                        tl.lo, tl.hi
                    ),
                ));
            }
            self.sats.push(RawSite {
                at: (s.a, s.b),
                text: self.text(s),
                lo,
                hi,
                bits: bits(lo, hi),
            });
            lo = lo.clamp(tl.lo, tl.hi);
            hi = hi.clamp(tl.lo, tl.hi);
            if !base.konst {
                node = self.node(
                    FnOp::Sat {
                        x: node,
                        lo: tl.lo,
                        hi: tl.hi,
                    },
                    lo,
                    hi,
                );
            }
        }
        Ok(Val::N(Num {
            lo,
            hi,
            s: tl.s,
            dim: tl.dim,
            f,
            lit: false,
            pct: tl.pct,
            v: node,
            ..base
        }))
    }
}

/// `x = coef * sqrt(rad) / s` rounded under the word, decided by integers (D16 item 5).
fn irr_round(i: &Irr, s: Rat, rm: Rm) -> Option<i128> {
    let q = i.coef.div(s)?;
    let neg = q.n < 0;
    let q = q.abs();
    // |x|^2 = q^2 * rad = p / d
    let sq = q.mul(q)?.mul(Rat::int(i.rad))?;
    let f = isqrt(sq.n.div_euclid(sq.d));
    // x is irrational: floor(|x|) = f and the fraction is inside (0, 1)
    let up_half = {
        let l = sq.n.checked_mul(4)?;
        let r = (2 * f + 1).checked_pow(2)?.checked_mul(sq.d)?;
        l >= r
    };
    let up = if up_half { f + 1 } else { f };
    Some(match rm {
        Rm::Trunc => {
            if neg {
                -f
            } else {
                f
            }
        }
        Rm::Floor => {
            if neg {
                -(f + 1)
            } else {
                f
            }
        }
        Rm::Ceil => {
            if neg {
                -f
            } else {
                f + 1
            }
        }
        Rm::Round | Rm::RoundEven => {
            if neg {
                -up
            } else {
                up
            }
        }
    })
}

// ---------------------------------------------------------------- items

fn matching(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let (o, c) = match b.get(open)? {
        b'{' => (b'{', b'}'),
        b'(' => (b'(', b')'),
        _ => return None,
    };
    let mut d = 0;
    for (i, ch) in b.iter().enumerate().skip(open) {
        if *ch == o {
            d += 1;
        } else if *ch == c {
            d -= 1;
            if d == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// The finding for the first name that a parameter or an earlier `let` already holds (C53126).
/// `placed` enters with each parameter's name and the byte where it starts.
fn name_twice(placed: &mut Vec<(String, (usize, usize))>, stmts: &[St]) -> Option<Dg> {
    for (n, at) in placed.iter_mut() {
        at.1 = at.0 + n.len();
    }
    for st in stmts {
        if let St::Let(n, at, ..) = st {
            if let Some((_, first)) = placed.iter().find(|(o, _)| o == n) {
                return Some(Dg {
                    code: "C53126",
                    at: *at,
                    note: String::new(),
                    args: vec![("name", n.clone())],
                    also: Some(*first),
                });
            }
            placed.push((n.clone(), *at));
        }
    }
    None
}

fn split_top(s: &str) -> Vec<&str> {
    let (mut out, mut d, mut a) = (Vec::new(), 0i32, 0);
    for (i, c) in s.char_indices() {
        match c {
            '<' | '[' | '(' => d += 1,
            '>' | ']' | ')' => d -= 1,
            ',' if d == 0 => {
                out.push(&s[a..i]);
                a = i + 1;
            }
            _ => {}
        }
    }
    if !s[a..].trim().is_empty() {
        out.push(&s[a..]);
    }
    out
}

fn auto_split(t: &str) -> (&str, bool) {
    let t = t.trim();
    match t.strip_suffix("auto").map(str::trim_end) {
        Some(r) if r.ends_with("+/-") => (r.trim_end_matches("+/-").trim(), true),
        _ => (t, false),
    }
}

impl Ctx {
    /// A dimensionless typed constant a task body can name: its mantissa and the fraction bits of
    /// its power-of-two scale; `None` for a name that is no such constant.
    pub(crate) fn scalar(&self, name: &str) -> Option<(i64, u8)> {
        let (_, v) = self.consts.iter().rev().find(|(n, _)| n == name)?;
        let Val::N(n) = v else { return None };
        if !n.konst || n.dim != Dim::dimensionless() || n.s.n != 1 {
            return None;
        }
        let frac = u8::try_from(n.s.d.checked_ilog2()?).ok()?;
        if frac > 31 || n.s.d != 1_i128 << frac {
            return None;
        }
        Some((i64::try_from(n.lo).ok()?, frac))
    }

    /// The mantissa of a typed constant that was read, at the scale of its type.
    pub(crate) fn const_mant(&self, name: &str) -> Option<i128> {
        self.consts
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| match v {
                Val::N(n) if n.konst => Some(n.lo),
                _ => None,
            })
    }

    /// Read a `const` item at `base` of its file, and remember a value it types; the findings of
    /// its value, when it is in the numeric subset and wrong.
    pub(crate) fn const_item(&mut self, item: &str, base: usize, opts: &Opts<'_>) -> Vec<Dg> {
        let Some((head, rest)) = item.split_once(':') else {
            return Vec::new();
        };
        let name = head.trim().trim_start_matches("const").trim().to_owned();
        let Some((ty_text, e)) = rest.split_once('=') else {
            return Vec::new();
        };
        let Some(Tp::Leaf(l)) = tp(ty_text) else {
            return Vec::new();
        };
        let e_off = item.len() - e.len();
        let e = e.split(';').next().unwrap_or(e);
        let Some(toks) = lex(e, base + e_off) else {
            return Vec::new();
        };
        let mut p = P {
            toks,
            pos: 0,
            src: e,
            base: base + e_off,
        };
        let Some(x) = p.expr() else {
            return Vec::new();
        };
        if p.pos != p.toks.len() {
            return Vec::new();
        }
        let mut ty = Ty {
            src: e,
            base: base + e_off,
            np: 0,
            env: Vec::new(),
            consts: &self.consts,
            opts,
            diags: Vec::new(),
            nb: None,
            wide: Vec::new(),
            sats: Vec::new(),
            ir: Vec::new(),
            res: Vec::new(),
        };
        let value = ty.eval(&x);
        let diags = std::mem::take(&mut ty.diags);
        let Ok(Val::N(mut n)) = value else {
            return diags;
        };
        if !n.konst || n.dim != l.dim {
            return diags;
        }
        if n.s != l.s {
            let Some(v) = n.value().and_then(|v| v.div(l.s)).filter(|m| m.is_int()) else {
                return diags;
            };
            n.lo = v.n;
            n.hi = v.n;
            n.s = l.s;
        }
        if n.lo < l.lo || n.hi > l.hi {
            return diags;
        }
        n.lit = false;
        self.consts.push((name, Val::N(n)));
        diags
    }

    /// Type one `fn` item at `base` of its file.
    pub(crate) fn fn_item(&self, item: &str, base: usize, opts: &Opts<'_>) -> FnRun {
        let mut run = FnRun::default();
        let Some(r) = self.fn_inner(item, base, opts, &mut run) else {
            run.summary = None;
            return run;
        };
        if run.diags.is_empty() && run.not_built.is_none() {
            run.summary = Some(r);
        }
        run
    }

    #[allow(clippy::too_many_lines)] // one pass: signature, body, stores
    fn fn_inner(
        &self,
        item: &str,
        base: usize,
        opts: &Opts<'_>,
        run: &mut FnRun,
    ) -> Option<RawSummary> {
        let after = item.strip_prefix("fn")?.trim_start();
        let name_end = after.find('(')?;
        after[..name_end].trim().clone_into(&mut run.name);
        let p0 = item.len() - after.len() + name_end;
        let p1 = matching(item, p0)?;
        let brace = p1 + item[p1..].find('{')?;
        let end = matching(item, brace)?;
        let params_text = &item[p0 + 1..p1];
        let ret_text = item[p1 + 1..brace].trim().strip_prefix("->");
        let (ret_ty, ret_auto) = match ret_text {
            Some(t) => {
                let (t, a) = auto_split(t);
                (Some(tp(t)?), a)
            }
            None => (None, false),
        };
        let mut params = Vec::new();
        let mut names = Vec::new();
        let mut placed: Vec<(String, (usize, usize))> = Vec::new();
        for ptxt in split_top(params_text) {
            let lead = ptxt.len() - ptxt.trim_start().len();
            let from = base + (ptxt.as_ptr().addr() - item.as_ptr().addr()) + lead;
            placed.push((ptxt.split(':').next()?.trim().to_owned(), (from, from)));
            let (n, t) = ptxt.split_once(':')?;
            let (t, auto) = auto_split(t);
            let idx = if auto { names.len() } else { usize::MAX };
            if auto {
                names.push(n.trim().to_owned());
            }
            params.push((n.trim().to_owned(), tp(t)?, idx));
        }
        let np = names.len();
        let mut inputs = opts.inputs.clone().unwrap_or_default().into_iter();
        let point = opts.inputs.is_some();
        let mut env = Vec::new();
        let mut ir = Vec::new();
        let mut irp = Vec::new();
        for (n, t, idx) in &params {
            let mut pc = ParamCx {
                point,
                inputs: &mut inputs,
                ir: &mut ir,
                params: &mut irp,
            };
            env.push((n.clone(), Self::param(t, *idx, np, n, &mut pc)?));
        }
        let body_off = brace + 1;
        let body = &item[body_off..end];
        let toks = lex(body, base + body_off)?;
        let mut p = P {
            toks,
            pos: 0,
            src: body,
            base: base + body_off,
        };
        let stmts = p.stmts()?;
        let twice = name_twice(&mut placed, &stmts);
        let twice_found = twice.is_some();
        let mut ty = Ty {
            src: body,
            base: base + body_off,
            np,
            env,
            consts: &self.consts,
            opts,
            diags: Vec::new(),
            nb: None,
            wide: Vec::new(),
            sats: Vec::new(),
            ir,
            res: Vec::new(),
        };
        let mut ret: Option<(Val, S)> = None;
        let mut res: R<()> = Ok(());
        for (i, st) in stmts.iter().enumerate() {
            res = (|| -> R<()> {
                if twice_found {
                    return Err(Fail::Stop);
                }
                match st {
                    St::Let(n, _, ann, e) => {
                        let v = ty.eval(e)?;
                        if let Val::N(nn) = &v {
                            ty.word(nn, e, "is bound by `let`")?;
                        }
                        let v = match ann {
                            None => v,
                            Some(t) => {
                                // An annotated `let` is typed like `return`: the scale, the range
                                // and the bound form are checked against the written type.
                                let (t, a) = auto_split(t);
                                match (&v, tp(t)) {
                                    (Val::N(nn), Some(Tp::Leaf(l))) => {
                                        let mut c = ty.coerce(nn, &l, a, e)?;
                                        c.pct = l.pct;
                                        Val::N(c)
                                    }
                                    _ => return Err(Fail::Skip),
                                }
                            }
                        };
                        ty.env.push((n.clone(), v));
                    }
                    St::Ret(e) | St::Tail(e) => {
                        if i + 1 != stmts.len() {
                            return Err(Fail::Skip);
                        }
                        let v = ty.eval(e)?;
                        ret = Some((v, e.clone()));
                    }
                }
                Ok(())
            })();
            if res.is_err() {
                break;
            }
        }
        if let Some(d) = twice {
            ty.diags.push(d);
        }
        run.diags = std::mem::take(&mut ty.diags);
        run.not_built = ty.nb.take();
        if res.is_err() {
            return None;
        }
        let (v, e) = ret?;
        let rt = ret_ty?;
        let mut fields = Vec::new();
        let r = ty.store(&v, &rt, ret_auto, &names, &e, "", &mut fields);
        run.diags = std::mem::take(&mut ty.diags);
        run.not_built = ty.nb.take();
        r.ok()?;
        Some(RawSummary {
            fields,
            wide: ty.wide,
            sats: ty.sats,
            ir: FnIr {
                nodes: ty.ir,
                params: irp,
                results: ty.res,
            },
        })
    }

    fn param(t: &Tp, idx: usize, np: usize, name: &str, pc: &mut ParamCx<'_>) -> Option<Val> {
        Some(match t {
            Tp::Leaf(l) => {
                let (lo, hi) = if pc.point {
                    let v = pc.inputs.next()?;
                    if v < l.lo || v > l.hi {
                        return None;
                    }
                    (v, v)
                } else {
                    (l.lo, l.hi)
                };
                let mut up = vec![Rat::ZERO; np];
                if idx != usize::MAX {
                    up[idx] = Rat::ONE;
                }
                let v = pc.push(name, false, l.lo, l.hi);
                Val::N(Num {
                    lo,
                    hi,
                    s: l.s,
                    dim: l.dim,
                    u0: Rat::ZERO,
                    up,
                    f: Rat::ZERO,
                    konst: false,
                    lit: false,
                    pct: l.pct,
                    v,
                })
            }
            Tp::Angle => {
                let v = pc.push(name, true, 0, 65535);
                if pc.point {
                    let x = pc.inputs.next()?;
                    Val::Angle(x, x, v)
                } else {
                    Val::Angle(0, 65535, v)
                }
            }
            Tp::Arr(n, e) => Val::Arr(
                (0..*n)
                    .map(|i| Self::param(e, idx, np, &format!("{name}[{i}]"), pc))
                    .collect::<Option<_>>()?,
            ),
            Tp::Agg(fs, e) => Val::Agg(
                fs.iter()
                    .map(|f| {
                        Some((
                            (*f).to_owned(),
                            Self::param(e, idx, np, &format!("{name}.{f}"), pc)?,
                        ))
                    })
                    .collect::<Option<_>>()?,
            ),
        })
    }
}

/// What reading a parameter list needs: the point inputs, and the program it starts.
struct ParamCx<'a> {
    point: bool,
    inputs: &'a mut std::vec::IntoIter<i128>,
    ir: &'a mut Vec<FnNode>,
    params: &'a mut Vec<IrParam>,
}

impl ParamCx<'_> {
    /// A scalar parameter: its entry and its node.
    fn push(&mut self, name: &str, angle: bool, lo: i128, hi: i128) -> u32 {
        let k = u32::try_from(self.params.len()).unwrap_or(0);
        self.params.push(IrParam {
            name: name.to_owned(),
            angle,
            lo,
            hi,
        });
        self.ir.push(FnNode {
            op: FnOp::Param(k),
            lo,
            hi,
        });
        u32::try_from(self.ir.len() - 1).unwrap_or(0)
    }
}

impl Ty<'_> {
    /// `n` as a value of the leaf type `l`: the scale, then the range, then the bound form (D19).
    /// One finding; shared by a result store and an annotated `let`.
    fn coerce(&mut self, n: &Num, l: &Leaf, auto: bool, at: &S) -> R<Num> {
        let tx = self.text(at);
        if n.dim != l.dim {
            return Err(self.dg(
                "R25301",
                at,
                format!("`{tx}` does not have the dimension of the result type"),
            ));
        }
        if l.pct && n.lit && n.konst {
            return Err(self.bare_pct(at));
        }
        let n = if n.konst && n.s != l.s {
            self.at_scale(n, l.s, at)?
        } else {
            n.clone()
        };
        if n.s != l.s {
            return Err(if n.s.cmp(l.s) == Ordering::Less && !(n.pct && l.pct) {
                self.dg(
                    "R25009",
                    at,
                    format!(
                        "`{tx}` is at scale {} and the result type at {}: no rounding word \
                             is written; end it with `.to(T, .round)` or another rounding word",
                        scale_text(n.s),
                        scale_text(l.s)
                    ),
                )
            } else {
                self.dg(
                    "Q25505",
                    at,
                    if n.s.cmp(l.s) == Ordering::Less {
                        format!(
                            "`{tx}` is at scale {} and the result type at {}: a store never \
                             changes a scale; narrow it with `.to(T, .round)` or another rounding \
                             word",
                            scale_text(n.s),
                            scale_text(l.s)
                        )
                    } else {
                        format!("`{tx}` is coarser than the result type; end it with `.to(T)`")
                    },
                )
            });
        }
        if n.lo < l.lo || n.hi > l.hi {
            return Err(self.dg(
                "R25001",
                at,
                format!(
                    "`{tx}` is {}..={} and the result type holds {}..={}",
                    n.lo, n.hi, l.lo, l.hi
                ),
            ));
        }
        if !auto && !n.bound_free() {
            return Err(self.dg(
                "R25401",
                at,
                format!(
                    "`{tx}` carries `+/- auto` into a result with no `+/- auto`; declare \
                         the result `+/- auto`, or write `.nominal`"
                ),
            ));
        }
        Ok(n)
    }
}

impl Ty<'_> {
    /// Store `v` into a place of type `t` (D19: the scale, then the range; one finding).
    #[allow(clippy::too_many_arguments)] // one recursive walk over the result type
    fn store(
        &mut self,
        v: &Val,
        t: &Tp,
        auto: bool,
        names: &[String],
        at: &S,
        field: &str,
        out: &mut Vec<BodyField>,
    ) -> R<()> {
        match (v, t) {
            (Val::Agg(fs), Tp::Agg(want, inner)) => {
                if fs.len() != want.len() || fs.iter().zip(*want).any(|((k, _), w)| k != w) {
                    return Err(Fail::Skip);
                }
                for (k, x) in fs {
                    self.store(x, inner, auto, names, at, k, out)?;
                }
                Ok(())
            }
            (Val::N(n), Tp::Leaf(l)) => {
                let n = self.coerce(n, l, auto, at)?;
                let node = self.nid(&n);
                self.res.push(node);
                let bound = auto.then(|| BodyBound {
                    c0: ratio(n.u0.add(n.f).unwrap_or(Rat::ZERO)),
                    coefs: names
                        .iter()
                        .zip(&n.up)
                        .map(|(k, r)| (regolith_diag::Symbol::new(k), ratio(*r)))
                        .collect(),
                });
                out.push(BodyField {
                    name: field.to_owned(),
                    lo: n.lo,
                    hi: n.hi,
                    scale: ratio(n.s),
                    ferr: ratio(n.f),
                    bound,
                });
                Ok(())
            }
            _ => Err(Fail::Skip),
        }
    }
}

fn ratio(r: Rat) -> Ratio {
    Ratio { num: r.n, den: r.d }
}

/// Type every top-level `const` and `fn` of `src`, in source order (the constants an item sees are
/// the ones before it). Pure; the item readers call the same typer.
pub fn analyze(src: &str, opts: &Opts<'_>) -> Vec<FnRun> {
    let mut ctx = Ctx::default();
    let mut out = Vec::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let a = i;
        let (mut d, mut e) = (0i32, None);
        while i < b.len() {
            match b[i] {
                b'(' | b'{' | b'[' => d += 1,
                b')' | b']' => d -= 1,
                b'}' => {
                    d -= 1;
                    if d == 0 {
                        e = Some(i + 1);
                        break;
                    }
                }
                b';' if d == 0 => {
                    e = Some(i + 1);
                    break;
                }
                b'/' if b.get(i + 1) == Some(&b'/') => {
                    while i < b.len() && b[i] != b'\n' {
                        i += 1;
                    }
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        let end = e.unwrap_or(b.len());
        let item = &src[a..end];
        if item.starts_with("const ") {
            ctx.const_item(item, a, opts);
        } else if item.starts_with("fn ") {
            out.push(ctx.fn_item(item, a, opts));
        }
        i = end;
    }
    out
}
