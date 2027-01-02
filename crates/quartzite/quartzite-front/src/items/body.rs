//! The statements and expressions of a task body (quartzite 3.1, 7, 8), slice subset: `static`s and
//! `let`s of type `bool`, an integer (`i8 i16 i32 u8 u16`) or `fixed<iN, frac: f>`; `if`/`else`; `+ - *`
//! (exact), the comparisons, `not`, unary `-` and `.to(T, ..)`.
//!
//! Every number carries its mantissa interval and its scale (a [`Num`]). `+ - *` never wrap: the
//! interval of the result is computed, and a store (`let T`, `<state> = ..`, a `static` initial value)
//! needs the interval inside the target, else `R25001 narrowing_without_mode`. A scale that
//! coarsens needs a rounding word (`R25009 fixed_precision_lost`); two scales in one operation are
//! `Q25505 fixed_scales_mixed`. This toolchain computes in 32 bits, so an interval outside `i32` is a
//! refusal as not built (a 64-bit result is `R25101 intermediate_over_64` only above 64 bits).

use crate::ops::{self, Recv};
use regolith_diag::Symbol;
use regolith_syntax::{Delim, Node, Span};

use super::{
    Kind, R, Rd, Stop, Tt, Unsup, V, Val, entry_trees, is_punct, unsupported_at, value, word,
};
use crate::types::{
    AggState, BinOp, CmpOp, DivMode, Expr, Kernel, Local, Num, Param, ParamTy, RangeMode, Rich,
    RichTy, Round, State, Stmt, Ty,
};

/// The statement forms, for a message.
const STMT: &str = "a statement `<state> = <expr>;`, `<param>.set(<expr>);`, \
                    `let <name> [: <type>] = <expr>;` or `if <bool> { .. } [else { .. }]`";
/// The expression forms, for a message.
const EXPR: &str = "an expression: a `bool` or number literal, a `static` or `let`, `not`, `-`, \
                    `+ - *`, a comparison or `.to(<type>, ..)`";
/// The state form, for a message.
const STATE: &str = "`static <name>: <type> = <literal>;`";
/// The types, for a message.
const TYPES: &str = "`bool`, `i8 i16 i32 u8 u16`, `fixed<iN, frac: f>` with N in 8, 16, 32 or `fixed<int<a..=b>, frac: f>` inside `i32` (the unlabelled `f` is read too) (`u32` and `int<a..=b>` for a `static` or `let`)";

const I32_LO: i64 = -(1 << 31);
const I32_HI: i64 = (1 << 31) - 1;

/// A decimal literal `mant / 10^dec`, before it is stored. `pct` is a `%` literal (`69%`, `69.0%`):
/// the value is the same exact decimal, `dec` is two more than the written places, and the written
/// places give its natural scale when it is bound with no declared type (N14-L492).
#[derive(Debug, Clone, Copy)]
struct Lit {
    mant: i128,
    dec: u32,
    pct: bool,
}

impl Lit {
    fn whole(mant: i128) -> Lit {
        Lit {
            mant,
            dec: 0,
            pct: false,
        }
    }

    fn pow10(self) -> i128 {
        10_i128.pow(self.dec)
    }

    /// The mantissa at scale `2^-frac * 10^-td` when exact.
    fn at_scale(self, frac: u8, td: u8) -> Option<i128> {
        let num = self
            .mant
            .checked_mul(1_i128 << frac)?
            .checked_mul(10_i128.checked_pow(u32::from(td))?)?;
        (num % self.pow10() == 0).then(|| num / self.pow10())
    }

    /// The mantissa at scale `frac` when exact.
    fn at(self, frac: u8) -> Option<i128> {
        self.at_scale(frac, 0)
    }

    /// The least scale at which the literal is exact.
    fn exact_frac(self) -> Option<u8> {
        (0..=24).find(|f| self.at(*f).is_some())
    }

    /// The mantissa at scale `2^-frac * 10^-td`, rounded by `mode`.
    fn rounded_scale(self, frac: u8, td: u8, mode: Round) -> Option<i128> {
        let num = self
            .mant
            .checked_mul(1_i128 << frac)?
            .checked_mul(10_i128.checked_pow(u32::from(td))?)?;
        let p = self.pow10();
        let (q, r) = (num.div_euclid(p), num.rem_euclid(p));
        Some(match mode {
            Round::Floor => q,
            Round::Ceil => q + i128::from(r != 0),
            Round::Trunc => q + i128::from(r != 0 && num < 0),
            Round::Nearest => {
                // nearest, ties away from zero
                let up = 2 * r > p || (2 * r == p && num >= 0);
                q + i128::from(up)
            }
        })
    }
}

/// An operand before it is typed by its place.
enum Opd {
    Lit(Lit),
    Typed(Expr, Ty),
}

/// The names in scope of one task body.
pub(super) struct Cx<'a> {
    pub(super) params: &'a [Param],
    pub(super) states: Vec<State>,
    pub(super) aggregates: Vec<AggState>,
    pub(super) locals: Vec<Local>,
    visible: Vec<u32>,
    /// The handle values bound by `let`, in scope (see `rich`).
    pub(super) binds: Vec<(Symbol, RichTy)>,
    /// Where each of `binds` was written.
    bind_spans: Vec<regolith_diag::Span>,
    /// The names among `binds` that hold a reading (`let v = s.read() catch return;`): a value
    /// with an error bound, compared by its ends and never as a `bool` (10.1).
    pub(super) readings: Vec<Symbol>,
    /// The `unmodelled` sets written at the top of the body (quartzite 35): read and carried,
    /// they are no statement.
    pub(super) sets: Vec<crate::types::UnmodelledSet>,
    /// How many blocks deep the reader is; a set belongs to the body, not to an `if` arm.
    depth: u32,
    /// The `shared` parameters whose `lock` body is being read (21.1, N14-L467).
    locked: Vec<u32>,
}

impl<'a> Cx<'a> {
    pub(super) fn new(params: &'a [Param]) -> Cx<'a> {
        Cx {
            params,
            states: Vec::new(),
            aggregates: Vec::new(),
            locals: Vec::new(),
            visible: Vec::new(),
            binds: Vec::new(),
            bind_spans: Vec::new(),
            readings: Vec::new(),
            sets: Vec::new(),
            depth: 0,
            locked: Vec::new(),
        }
    }

    /// The type of the handle value bound to `name`.
    pub(super) fn bind(&self, name: &str) -> Option<RichTy> {
        self.binds
            .iter()
            .rev()
            .find(|(n, _)| n.as_str() == name)
            .map(|(_, t)| *t)
    }

    /// Where `name` was first written in this body: a parameter, a `static`, a `let` number or a
    /// `let` handle value in scope.
    fn first_place(&self, name: &str) -> Option<regolith_diag::Span> {
        let local = |i: &u32| &self.locals[*i as usize];
        self.params
            .iter()
            .find(|p| p.name.as_str() == name)
            .map(|p| p.span.clone())
            .or_else(|| {
                let s = self.states.iter().find(|s| s.name.as_str() == name);
                s.map(|s| s.span.clone())
            })
            .or_else(|| {
                let l = self
                    .visible
                    .iter()
                    .map(local)
                    .find(|l| l.name.as_str() == name);
                l.map(|l| l.span.clone())
            })
            .or_else(|| {
                let at = self.binds.iter().position(|(n, _)| n.as_str() == name)?;
                self.bind_spans.get(at).cloned()
            })
    }

    /// The parameter `name`, with its index.
    pub(super) fn param(&self, name: &str) -> Option<(u32, &Param)> {
        let i = self.params.iter().position(|p| p.name.as_str() == name)?;
        Some((u32::try_from(i).ok()?, &self.params[i]))
    }

    /// The type of the `shared T` parameter `name`, with its index.
    pub(super) fn shared_param(&self, name: &str) -> Option<(u32, Ty)> {
        let (i, p) = self.param(name)?;
        match &p.ty {
            ParamTy::Shared(t) => Some((i, ty_of_text(t.as_str())?)),
            _ => None,
        }
    }

    /// `Q34101 shared_access_outside_lock` at `at`: the `shared` parameter `name` (number `param`)
    /// is touched other than by `.write(..)` or inside its `lock` (21.1; N14-L466, N14-L467). The
    /// object is named by the `run` line, so the run line adds its name to the finding later.
    fn outside_lock(rd: &mut Rd<'_>, (name, param): (&str, u32), at: Span) -> Stop {
        let stop = rd.user_note(
            "Q34101",
            at,
            format!(
                "the `shared` parameter `{name}` is touched outside `lock`; write \
                 `lock {name} {{ .. }}` or `{name}.write(<value>)`"
            ),
        );
        let found = rd.diags.len().saturating_sub(1);
        rd.shared_touches.push((found, String::new(), param));
        stop
    }

    /// Whether `name` is a `static` or a `let` number.
    pub(super) fn names_a_number(&self, name: &str) -> bool {
        self.lookup(name).is_some()
    }

    fn lookup(&self, name: &str) -> Option<(Expr, Ty)> {
        for i in self.visible.iter().rev() {
            let l = &self.locals[*i as usize];
            if l.name.as_str() == name {
                return Some((Expr::Local(*i), l.ty));
            }
        }
        let i = self.states.iter().position(|s| s.name.as_str() == name)?;
        Some((Expr::State(u32::try_from(i).ok()?), self.states[i].ty))
    }
}

fn index(i: usize) -> R<u32> {
    u32::try_from(i).map_err(|_| {
        Stop::Defect(crate::types::FrontDefect::Internal(
            "index over u32".to_owned(),
        ))
    })
}

/// `bool`, an integer or `fixed<iN, frac: f>` from its text, spaces dropped.
pub(super) fn ty_of_text(text: &str) -> Option<Ty> {
    let t: String = squeezed(text);
    let int = int_bounds;
    if t == "bool" {
        return Some(Ty::Bool);
    }
    if let super::pct::PctRead::Built(n) = super::pct::read(&t) {
        return Some(Ty::Num(n));
    }
    // an angle, 65536 to the turn: a wrapping `u16` for the integer kernels
    if t == "rot2<u16>" {
        return Some(Ty::Num(Num {
            lo: 0,
            hi: 65535,
            frac: 0,
            dec: 0,
        }));
    }
    if let Some(r) = int(&t) {
        return Some(Ty::Num(Num {
            lo: r.0,
            hi: r.1,
            frac: 0,
            dec: 0,
        }));
    }
    let inner = t.strip_prefix("fixed<")?.strip_suffix('>')?;
    let (repr, f) = inner.split_once(',')?;
    let (lo, hi, frac) = match int(repr).or_else(|| wide_bounds(repr)) {
        Some((lo, hi)) => {
            let f = scale_upto(64, f)?;
            frac_fits(lo, hi, f).then_some((lo, hi, f))?
        }
        None => fixed_int_read(repr, f)?,
    };
    Some(Ty::Num(Num {
        lo,
        hi,
        frac,
        dec: 0,
    }))
}

/// The interval of the integer type `s` (`i8 i16 i32 u8 u16`), the repr of a `fixed<.., f>`.
fn int_bounds(s: &str) -> Option<(i64, i64)> {
    Some(match s {
        "i8" => (-128, 127),
        "i16" => (-32768, 32767),
        "i32" => (I32_LO, I32_HI),
        "u8" => (0, 255),
        "u16" => (0, 65535),
        _ => return None,
    })
}

/// The interval of a stored integer wider than the 32-bit body computes in, `u32` or `i64`: read only as the
/// repr of a `fixed<.., frac: f>` (8.1.1, R3-5). `u64` does not fit `Num` and stays not built.
fn wide_bounds(s: &str) -> Option<(i64, i64)> {
    Some(match s {
        "u32" => (0, i64::from(u32::MAX)),
        "i64" => (i64::MIN, i64::MAX),
        _ => return None,
    })
}

/// The fraction bits `f` fit the width of the stored integer `lo..=hi` of `iN` or `uN`: a signed
/// integer holds at most `N - 1`, an unsigned one `N` (a scale of `2^-f` below the sign bit).
pub(super) fn frac_fits(lo: i64, hi: i64, f: u8) -> bool {
    let bits = (i128::from(hi) - i128::from(lo) + 1).ilog2();
    u32::from(f) <= bits - u32::from(lo < 0)
}

/// The widest type that fits, `fixed<i16, frac: 15>`, when `text` holds a `fixed<iN, frac: f>` or
/// `fixed<uN, frac: f>` whose scale is a valid number but does not fit the width.
pub(super) fn fraction_misfit(text: &str) -> Option<String> {
    let t: String = squeezed(text);
    let mut rest = t.as_str();
    while let Some(i) = rest.find("fixed<") {
        rest = &rest[i + "fixed<".len()..];
        let Some((repr, tail)) = rest.split_once(',') else {
            continue;
        };
        let (Some((lo, hi)), Some(f)) = (
            int_bounds(repr),
            scale_upto(255, tail.split('>').next().unwrap_or("")),
        ) else {
            continue;
        };
        if !frac_fits(lo, hi, f) {
            let most = (i128::from(hi) - i128::from(lo) + 1).ilog2() - u32::from(lo < 0);
            return Some(format!("fixed<{repr}, frac: {most}>"));
        }
    }
    None
}

/// `R10201 syntax_unexpected` at the start of a type (`at`) whose fraction does not fit its width.
pub(super) fn misfit_stop(rd: &mut Rd<'_>, at: Span, text: &str) -> Option<Stop> {
    if let Some(stop) = super::spelling::spelling_stop(rd, at, text) {
        return Some(stop);
    }
    let fix = fraction_misfit(text)?;
    Some(rd.user_note(
        "R10201",
        at,
        format!("the fraction of `{text}` does not fit its width: a signed integer holds at most N - 1 fraction bits, an unsigned one N; write at most `{fix}`"),
    ))
}

/// The scale `f` of a `fixed<.., f>` or `fixed<.., frac: f>`: digits only (no sign, no point), `0..=31`;
/// the label `frac:` is the same scale.
pub(super) fn scale_digits(f: &str) -> Option<u8> {
    scale_upto(31, f)
}

/// The scale of a `fixed<iW, frac: n>` or `fixed<uW, frac: n>`: digits only, at most 64 (the width check is the caller's).
pub(super) fn scale_wide(f: &str) -> Option<u8> {
    scale_upto(64, f)
}

/// A scale as written, `n` or `frac:n`, digits only, at most `max`.
fn scale_upto(max: u8, f: &str) -> Option<u8> {
    let f = f.trim();
    let f = f.strip_prefix("frac:").map_or(f, str::trim_start);
    let digits = f.bytes().all(|b| b.is_ascii_digit());
    digits.then(|| f.parse().ok())?.filter(|f| *f <= max)
}

/// `fixed<int<lo..=hi>, frac: f>` from the text of its repr and of its `f`: the mantissa interval and the
/// scale, or nothing (a refusal; no bound or scale is ever clamped to fit).
pub(super) fn fixed_int_read(repr: &str, f: &str) -> Option<(i64, i64, u8)> {
    let (lo, hi) = fixed_int_bounds(repr)?;
    Some((lo, hi, scale_digits(f.trim())?))
}

/// The mantissa interval of the repr `int<lo..=hi>` of a `fixed<int<lo..=hi>, frac: f>` (8.1): two whole
/// numbers, `lo <= hi`, both inside `i32` (the body computes in 32 signed bits, so `0..=u32::MAX`
/// is not read here, N14-L488). A bound is an optional `-` and digits, with a single `_` only
/// between two digits; anything else is not read, and a bound is never clamped to fit.
fn fixed_int_bounds(repr: &str) -> Option<(i64, i64)> {
    let t: String = squeezed(repr);
    let (lo, hi) = t
        .strip_prefix("int<")?
        .strip_suffix('>')?
        .split_once("..=")?;
    let whole = |s: &str| -> Option<i64> {
        let digits = s.strip_prefix('-').unwrap_or(s);
        let first = digits.chars().next()?;
        let last = digits.chars().last()?;
        let shape = first.is_ascii_digit()
            && last.is_ascii_digit()
            && !digits.contains("__")
            && digits.chars().all(|c| c.is_ascii_digit() || c == '_');
        shape.then(|| s.replace('_', "").parse::<i64>().ok())?
    };
    let (lo, hi) = (whole(lo)?, whole(hi)?);
    (lo <= hi && lo >= I32_LO && hi <= I32_HI).then_some((lo, hi))
}

/// `int<a..=b>` with two whole literals, `a <= b`, inside `i32` or inside `0..=u32::MAX` (N14-L488).
fn int_range(text: &str) -> Option<Num> {
    let t: String = squeezed(text);
    let (lo, hi) = t
        .strip_prefix("int<")?
        .strip_suffix('>')?
        .split_once("..=")?;
    let whole = |s: &str| s.replace('_', "").parse::<i64>().ok();
    let (lo, hi) = (whole(lo)?, whole(hi)?);
    let inside = (lo >= I32_LO && hi <= I32_HI) || (lo >= 0 && hi <= U32.hi);
    (lo <= hi && inside).then_some(Num {
        lo,
        hi,
        frac: 0,
        dec: 0,
    })
}

/// The type written in `ts`, or a refusal naming it.
fn read_ty(rd: &mut Rd<'_>, ts: &[Tt<'_>]) -> R<Ty> {
    let (Some(first), Some(last)) = (ts.first(), ts.last()) else {
        return Err(Unsup::item(
            "type",
            format!("a type is missing; this toolchain reads {TYPES}"),
        )
        .into());
    };
    let at = Span::new(first.span().start, last.span().end);
    let text = at.text(rd.src);
    // `u32` is read here only: a `static` or `let` holds it and copies it (split 1, N14-L484); every
    // computed use is refused by `u32_operand`, because the body computes in 32 signed bits
    if text.trim() == "u32" {
        return Ok(Ty::Num(U32));
    }
    if let Some(n) = int_range(text) {
        return Ok(Ty::Num(n));
    }
    if let Some(stop) = misfit_stop(rd, first.span(), text) {
        return Err(stop);
    }
    ty_of_text(text).ok_or_else(|| {
        let form = word(first, rd.src).unwrap_or(text);
        Unsup::new(
            form,
            first.span(),
            format!("the type `{text}`; this toolchain reads {TYPES}"),
        )
        .into()
    })
}

/// `static <name>: <type> = <literal>;`.
pub(super) fn state(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> R<()> {
    let [_, n, colon, rest @ ..] = ets else {
        return Err(unsupported_at(ets.get(2..).unwrap_or_default(), rd.src, STATE).into());
    };
    let eq = rest.iter().position(|t| is_punct(t, rd.src, "="));
    let (Some(name), true, Some(eq)) = (word(n, rd.src), is_punct(colon, rd.src, ":"), eq) else {
        return Err(unsupported_at(&ets[2..], rd.src, STATE).into());
    };
    let init = &rest[eq + 1..];
    // `= .zero`: the lifecycle `init` of an aggregate type (4.12 `PidState`)
    if let [dot, z] = init
        && is_punct(dot, rd.src, ".")
        && word(z, rd.src) == Some("zero")
    {
        let ty = super::decl::read_ty(rd, &rest[..eq])?;
        if let Some(bad) = super::decl::unresolved(&ty, &[]) {
            return Err(Unsup::new(
                bad.as_str(),
                rest[0].span(),
                format!(
                    "the type `{}`; this toolchain declares the std types only",
                    bad.as_str()
                ),
            )
            .into());
        }
        cx.aggregates.push(AggState {
            name: Symbol::new(name),
            ty,
            span: rd.span(span),
        });
        return Ok(());
    }
    let ty = read_ty(rd, &rest[..eq])?;
    let v = value(init, rd.src)?;
    let opd = cx.operand(rd, &v)?;
    let e = store(rd, opd, ty, v.span)?;
    let init = match e {
        Expr::Bool(b) => i64::from(b),
        Expr::Const(c) => c,
        _ => {
            return Err(Unsup::new(
                v.span.text(rd.src),
                v.span,
                "a `static` initial value that is not a literal; write a literal",
            )
            .into());
        }
    };
    cx.states.push(State {
        name: Symbol::new(name),
        ty,
        init,
        span: rd.span(span),
    });
    Ok(())
}

/// The statements of a block, one scope.
fn block(cx: &mut Cx<'_>, rd: &mut Rd<'_>, b: &Node) -> R<Vec<Stmt>> {
    let (mark, binds) = (cx.visible.len(), cx.binds.len());
    cx.depth += 1;
    let out = stmts(cx, rd, b, b.entries());
    cx.depth -= 1;
    cx.visible.truncate(mark);
    cx.binds.truncate(binds);
    cx.bind_spans.truncate(binds);
    out
}

/// The statements of the entries of `b`; a finding in one does not stop the next.
pub(super) fn stmts<'n>(
    cx: &mut Cx<'_>,
    rd: &mut Rd<'_>,
    _b: &Node,
    entries: impl Iterator<Item = &'n Node>,
) -> R<Vec<Stmt>> {
    let mut out = Vec::new();
    let mut user = false;
    for e in entries {
        if rd.unterminated(e) {
            user = true;
            continue;
        }
        let ets = entry_trees(e, rd.src);
        if ets.first().and_then(|t| word(t, rd.src)) == Some("static") {
            return Err(Unsup::new(
                "static",
                e.span,
                "a `static` after a statement; write every `static` first in the body",
            )
            .into());
        }
        if ets.first().and_then(|t| word(t, rd.src)) == Some("unmodelled") {
            match task_set(cx, rd, &ets, e.span) {
                Ok(()) => {}
                Err(Stop::User) => user = true,
                Err(d) => return Err(d),
            }
            continue;
        }
        // `_ = <name>;`: the value is read and dropped; it makes no statement.
        if let [u, eq, v] = ets.as_slice()
            && word(u, rd.src) == Some("_")
            && is_punct(eq, rd.src, "=")
            && let Some(name) = word(v, rd.src)
            && (cx.bind(name).is_some() || cx.names_a_number(name))
        {
            continue;
        }
        match stmt(cx, rd, &ets, e.span) {
            Ok(s) => out.push(s),
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    if user { Err(Stop::User) } else { Ok(out) }
}

/// An `unmodelled <set> { .. }` of the task body: read and kept in `cx`, not a statement.
fn task_set(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> R<()> {
    if cx.depth > 0 {
        return Err(rd.user_note(
            "R10201",
            ets[0].span(),
            "an `unmodelled` set belongs to the task body, not to an `if` arm: write it before \
             the statements"
                .to_owned(),
        ));
    }
    let set = super::claims::read_set(rd, ets, span, None)?;
    cx.sets.push(set);
    Ok(())
}

/// One statement.
fn stmt(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> R<Stmt> {
    // `<alias>.<resource>..<method>(..)`: the task names a board resource instead of a parameter.
    // Kept as `Stmt::BoardPath`; stage 3 raises `Q34018 context_resource_not_parameter` (20.1
    // rule 11; N14-L416).
    if let [head, dot, .., last_dot, _, Tt::Group(Delim::Paren, _, _)] = ets
        && rd
            .alias
            .as_deref()
            .is_some_and(|a| word(head, rd.src) == Some(a))
        && is_punct(dot, rd.src, ".")
        && is_punct(last_dot, rd.src, ".")
        && ets.len() >= 6
    {
        let (a, b) = (ets[2].span().start as usize, last_dot.span().start as usize);
        let r = rd.src.get(a..b).unwrap_or_default();
        return Ok(Stmt::BoardPath {
            path: Symbol::new(r),
            span: rd.span(span),
        });
    }
    if super::duty::is_duty(ets, rd.src) {
        return super::duty::duty_stmt(cx, rd, ets, span);
    }
    if let Some(first) = ets.first().and_then(|t| word(t, rd.src))
        && let Some((param, ty)) = cx.shared_param(first)
    {
        return shared_stmt(cx, rd, ets, (param, ty), span);
    }
    match ets {
        [k, rest @ ..] if word(k, rd.src) == Some("lock") => lock_stmt(cx, rd, rest, span),
        [k, rest @ ..] if word(k, rd.src) == Some("let") => let_stmt(cx, rd, rest, span),
        [k, ..] if word(k, rd.src) == Some("if") => if_stmt(cx, rd, ets, span),
        [k] if word(k, rd.src) == Some("return") => Ok(Stmt::Return {
            span: rd.span(span),
        }),
        [k, rest @ ..] if word(k, rd.src) == Some("return") => Err(unsupported_at(
            rest,
            rd.src,
            "`return;` with no value: a task has no return value",
        )
        .into()),
        [n, eq, rest @ ..]
            if word(n, rd.src).is_some()
                && (is_punct(eq, rd.src, "=") || compound_infix(eq, rd.src).is_some()) =>
        {
            let name = word(n, rd.src).unwrap_or_default();
            let mut v = value(rest, rd.src)?;
            // `x +|= e;` is `x = x +| e;` (N14-L489)
            if let Some(op) = compound_infix(eq, rd.src) {
                let lhs = Val {
                    v: V::Word(name.to_owned()),
                    span: n.span(),
                };
                let span = Span::new(n.span().start, v.span.end);
                v = Val {
                    v: V::Binary(op.to_owned(), eq.span(), Box::new(lhs), Box::new(v)),
                    span,
                };
            }
            let Some(i) = cx.states.iter().position(|s| s.name.as_str() == name) else {
                return Err(rd.unresolved(name, n.span()));
            };
            let opd = cx.operand(rd, &v);
            let target = cx.states[i].ty;
            Ok(Stmt::Assign {
                state: index(i)?,
                value: store(rd, opd?, target, v.span)?,
                span: rd.span(span),
            })
        }
        [p, dot, m, Tt::Group(Delim::Paren, args, _)]
            if is_punct(dot, rd.src, ".")
                && word(p, rd.src).is_some()
                && word(m, rd.src).is_some() =>
        {
            pin_call_stmt(cx, rd, (p, m, args), span)
        }
        _ if super::calls::is_match(ets, rd.src) => super::calls::match_stmt(cx, rd, ets, span),
        _ if super::calls::is_call(ets, rd.src) => super::calls::call_stmt(cx, rd, ets, span),
        _ => Err(unsupported_at(stmt_rest(ets, rd.src), rd.src, STMT).into()),
    }
}

/// `p.method(args)`: a call on a pin parameter; only `.set(<expr>)` on a `Pin[Output]` lowers.
fn pin_call_stmt(
    cx: &mut Cx<'_>,
    rd: &mut Rd<'_>,
    (p, m, args): (&Tt<'_>, &Tt<'_>, &[Tt<'_>]),
    span: Span,
) -> R<Stmt> {
    let (pname, method) = (
        word(p, rd.src).unwrap_or_default(),
        word(m, rd.src).unwrap_or_default(),
    );
    let Some(i) = cx.params.iter().position(|q| q.name.as_str() == pname) else {
        return Err(rd.unresolved(pname, p.span()));
    };
    if let Some(refusal) = not_a_pin_set(&cx.params[i].ty, method, m.span()) {
        return Err(refusal);
    }
    let v = value(args, rd.src)?;
    let opd = cx.operand(rd, &v)?;
    Ok(Stmt::PinSet {
        param: index(i)?,
        value: store(rd, opd, Ty::Bool, v.span)?,
        span: rd.span(span),
    })
}

/// The refusal of the method `method` on a pin parameter of type `ty`, or `None` for `.set(..)` on a
/// `Pin[Output]`; an input pin is read and never set.
fn not_a_pin_set(ty: &ParamTy, method: &str, at: Span) -> Option<Stop> {
    let (on, hint) = if *ty == ParamTy::Input {
        (
            "a `Pin[Input]`",
            "an input pin is read, and `.set(<expr>)` is for a `Pin[Output]`",
        )
    } else if ops::find(Recv::PinOutput, method).is_some() {
        return None;
    } else {
        (
            "a `Pin[Output]`",
            "this toolchain reads `.set(<expr>)` there",
        )
    };
    Some(
        Unsup::new(
            method,
            at,
            format!("the method `.{method}(..)` on {on}; {hint}"),
        )
        .into(),
    )
}

/// A statement that begins with a `shared T` parameter: `<p>.write(<expr>);` is lowered anywhere
/// (21.1, N14-L466); inside `lock <p> { .. }` also `<p> = <expr>;`, `<p> +|= <expr>;` and
/// `<p> -|= <expr>;` (N14-L467). `.read()` is not lowered (it needs a `shared` value in an
/// expression), and any other touch is `Q34101 shared_access_outside_lock` at the name.
fn shared_stmt(
    cx: &Cx<'_>,
    rd: &mut Rd<'_>,
    ets: &[Tt<'_>],
    (param, ty): (u32, Ty),
    span: Span,
) -> R<Stmt> {
    let name = word(&ets[0], rd.src).unwrap_or_default();
    let outside = |rd: &mut Rd<'_>| Cx::outside_lock(rd, (name, param), ets[0].span());
    if cx.locked.contains(&param)
        && let Some(op) = ets.get(1).and_then(|t| compound_op(t, rd.src))
    {
        return locked_store(cx, rd, (param, ty), (&ets[1..], op), (name, span));
    }
    let [_, dot, m, Tt::Group(Delim::Paren, args, _)] = ets else {
        return Err(outside(rd));
    };
    if !is_punct(dot, rd.src, ".") {
        return Err(outside(rd));
    }
    match word(m, rd.src) {
        Some("write") => {
            let v = value(args, rd.src)?;
            let opd = cx.operand(rd, &v)?;
            Ok(Stmt::SharedWrite {
                param,
                value: store(rd, opd, ty, v.span)?,
                span: rd.span(span),
            })
        }
        Some(w) if ops::find(Recv::Shared, w).is_some() => Err(Unsup::new(
            "read",
            m.span(),
            format!(
                "`{name}.read();` as a statement reads a value and drops it; write \
                 `let v = {name}.read();`"
            ),
        )
        .into()),
        _ => Err(outside(rd)),
    }
}

/// The infix operator of `+|= -|= +%= -%=`, the compound assignments of a `static` (N14-L489).
fn compound_infix(t: &Tt<'_>, src: &str) -> Option<&'static str> {
    ["+|", "-|", "*|", "+%", "-%"]
        .into_iter()
        .find(|op| is_punct(t, src, &format!("{op}=")))
}

/// The assignment operator a tree is: `=`, `+|=` or `-|=` (a saturating sum or difference).
fn compound_op(t: &Tt<'_>, src: &str) -> Option<&'static str> {
    ["=", "+|=", "-|="]
        .into_iter()
        .find(|op| is_punct(t, src, op))
}

/// `<p> = <expr>;`, `<p> +|= <expr>;` and `<p> -|= <expr>;` inside `lock <p>`: one store of the
/// whole object. The saturating forms store the sum or difference clamped to the type of the
/// object; a plain `=` stores a value inside the type, as `.write` does (21.1, N14-L467).
fn locked_store(
    cx: &Cx<'_>,
    rd: &mut Rd<'_>,
    (param, ty): (u32, Ty),
    (rest, op): (&[Tt<'_>], &str),
    (name, span): (&str, Span),
) -> R<Stmt> {
    let rhs = value(&rest[1..], rd.src)?;
    let (opd, at) = match (op, ty) {
        ("=", _) => (cx.operand(rd, &rhs)?, rhs.span),
        (_, Ty::Bool) => {
            return Err(rd.user_note(
                "R25301",
                rest[0].span(),
                format!("`{op}` on `{name}`, a `bool`, which has no sum"),
            ));
        }
        (_, Ty::Num(to)) => {
            let at = Span::new(span.start, rhs.span.end);
            let name_end = span.start + u32::try_from(name.len()).unwrap_or(0);
            let lhs = Val {
                v: V::Word(name.to_owned()),
                span: Span::new(span.start, name_end),
            };
            let sum = Val {
                v: V::Binary(
                    op[..1].to_owned(),
                    rest[0].span(),
                    Box::new(lhs),
                    Box::new(rhs),
                ),
                span: at,
            };
            let Opd::Typed(e, Ty::Num(from)) = cx.operand(rd, &sum)? else {
                return Err(unsupported_at(rest, rd.src, STMT).into());
            };
            let cv = Conv {
                to,
                round: None,
                range: Some(RangeMode::Sat),
                unbuilt: None,
            };
            let text = at.text(rd.src).to_owned();
            (conv_num(rd, e, from, at, &text, cv)?, at)
        }
    };
    Ok(Stmt::SharedWrite {
        param,
        value: store(rd, opd, ty, at)?,
        span: rd.span(span),
    })
}

/// `lock <p> [budget <d>] { .. }` after the `lock`, with `<p>` a `shared T` parameter (21.1,
/// N14-L467). The body is one scope in which `<p>` is readable and writable. The `budget` is the
/// CPU bound of a masked region (21.3); a lock that is elided has no region, so it is not carried.
fn lock_stmt(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Stmt> {
    const FORM: &str = "`lock <shared parameter> [budget <duration>] { .. }`";
    let (head, body, budget) = match ts {
        [h, Tt::Block(b)] => (h, b, None),
        [h, k, d, Tt::Block(b)]
            if word(k, rd.src) == Some("budget") && !matches!(d, Tt::Block(_) | Tt::Group(..)) =>
        {
            (h, b, Some(d))
        }
        _ => return Err(unsupported_at(ts, rd.src, FORM).into()),
    };
    let Some(name) = word(head, rd.src) else {
        return Err(unsupported_at(
            ts,
            rd.src,
            "a `lock` of one `shared` parameter; `lock (a, b)` is one raise to two ceilings, which is not built",
        )
        .into());
    };
    let Some((param, _)) = cx.shared_param(name) else {
        return Err(Unsup::new(
            name,
            head.span(),
            format!("`lock {name}`; this toolchain locks a `shared T` task parameter ({FORM})"),
        )
        .into());
    };
    if cx.locked.contains(&param) {
        return Err(
            unsupported_at(ts, rd.src, "a `lock` inside the `lock` of the same object").into(),
        );
    }
    let budget_s = match budget {
        Some(d) => {
            let v = value(std::slice::from_ref(d), rd.src)?;
            Some(rd.qty(&v, Kind::Time)?)
        }
        None => None,
    };
    cx.locked.push(param);
    let body = block(cx, rd, body);
    cx.locked.pop();
    Ok(Stmt::Lock {
        param,
        body: body?,
        budget_s,
        span: rd.span(span),
    })
}

/// The tree a refused statement is named by: its first tree, or for `<word> = ..` the first tree
/// after the part that was read.
fn stmt_rest<'a, 'n>(ets: &'a [Tt<'n>], src: &str) -> &'a [Tt<'n>] {
    match ets {
        [n, eq, ..] if word(n, src).is_some() && is_punct(eq, src, "=") => &ets[2..],
        _ => ets,
    }
}

/// `let <name> [: <type>] = <expr>;` after the `let`.
fn let_stmt(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Stmt> {
    let eq = ts.iter().position(|t| is_punct(t, rd.src, "="));
    let (Some(n), Some(eq)) = (ts.first().and_then(|t| word(t, rd.src)), eq) else {
        return Err(unsupported_at(ts, rd.src, "`let <name> [: <type>] = <expr>;`").into());
    };
    if let Some(first) = cx.first_place(n) {
        return Err(rd.name_taken(n, &first, ts[0].span(), "this body"));
    }
    let declared = match ts.get(1..eq) {
        Some([colon, ty @ ..]) if is_punct(colon, rd.src, ":") => Some(read_ty(rd, ty)?),
        Some([]) => None,
        _ => {
            return Err(
                unsupported_at(&ts[1..], rd.src, "`let <name> [: <type>] = <expr>;`").into(),
            );
        }
    };
    let v = value(&ts[eq + 1..], rd.src)?;
    if declared.is_none() && super::rich::is_rich(cx, &v) {
        let bound = super::rich::bind(cx, rd, n, &v, span)?;
        cx.bind_spans.push(rd.span(span));
        return Ok(bound);
    }
    let opd = cx.operand(rd, &v)?;
    let (e, ty) = match (declared, opd) {
        (Some(t), o) => (store(rd, o, t, v.span)?, t),
        (None, Opd::Typed(e, t)) => (e, t),
        (None, Opd::Lit(l)) => {
            if l.pct {
                // a `%` literal bound with no type: a singleton at its written scale, so `69%`,
                // `69.0%` and `69.00%` are three types of one value (N14-L492)
                let m = checked_i64(rd, Some(l.mant), v.span)?;
                let Ok(dec) = u8::try_from(l.dec) else {
                    return Err(Unsup::new(
                        v.span.text(rd.src),
                        v.span,
                        "a `%` literal with too many places",
                    )
                    .into());
                };
                let ty = Ty::Num(Num {
                    lo: m,
                    hi: m,
                    frac: 0,
                    dec,
                });
                let local = index(cx.locals.len())?;
                cx.locals.push(Local {
                    name: Symbol::new(n),
                    ty,
                    span: rd.span(span),
                });
                cx.visible.push(local);
                return Ok(Stmt::Let {
                    local,
                    value: Expr::Const(m),
                    span: rd.span(span),
                });
            }
            let Some(frac) = l.exact_frac() else {
                return Err(rd.user_note(
                    "R25009",
                    v.span,
                    format!(
                        "{} is not exact at any scale this toolchain reads",
                        v.span.text(rd.src)
                    ),
                ));
            };
            let m = checked_i64(rd, l.at(frac), v.span)?;
            (
                Expr::Const(m),
                Ty::Num(Num {
                    lo: m,
                    hi: m,
                    frac,
                    dec: 0,
                }),
            )
        }
    };
    let local = index(cx.locals.len())?;
    cx.locals.push(Local {
        name: Symbol::new(n),
        ty,
        span: rd.span(span),
    });
    cx.visible.push(local);
    Ok(Stmt::Let {
        local,
        value: e,
        span: rd.span(span),
    })
}

/// The condition of an `if`: a number expression or a comparison of handle values.
enum Cond {
    Plain(Expr),
    Rich(Rich),
}

/// `if <cond> { .. } [else { .. } | else if ..]`.
fn if_stmt(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> R<Stmt> {
    let Some(at) = ets.iter().position(|t| matches!(t, Tt::Block(_))) else {
        return Err(unsupported_at(&ets[1..], rd.src, "`if <bool> { .. }`").into());
    };
    let Tt::Block(then_block) = &ets[at] else {
        return Err(unsupported_at(ets, rd.src, STMT).into());
    };
    if at == 1 {
        return Err(unsupported_at(&ets[1..], rd.src, "a condition after `if`").into());
    }
    let v = value(&ets[1..at], rd.src)?;
    // A comparison of values built from the handles (`v.hi > 31.2V`) is a branch of its own.
    let cond = if super::rich::is_rich(cx, &v) {
        super::rich::condition(cx, rd, &v).map(Cond::Rich)
    } else {
        cx.operand(rd, &v)
            .and_then(|o| store(rd, o, Ty::Bool, v.span))
            .map(Cond::Plain)
    };
    let then = block(cx, rd, then_block);
    let els = match &ets[at + 1..] {
        [] => Ok(Vec::new()),
        [e, Tt::Block(b)] if word(e, rd.src) == Some("else") => block(cx, rd, b),
        [e, rest @ ..] if word(e, rd.src) == Some("else") && !rest.is_empty() => {
            let inner = Span::new(rest[0].span().start, span.end);
            if_stmt(cx, rd, rest, inner).map(|s| vec![s])
        }
        rest => Err(unsupported_at(rest, rd.src, "`else { .. }` or `else if ..`").into()),
    };
    let (then, els, span) = (then?, els?, rd.span(span));
    Ok(match cond? {
        Cond::Rich(cond) => Stmt::Branch {
            cond,
            then,
            els,
            span,
        },
        Cond::Plain(cond) => Stmt::If {
            cond,
            then,
            els,
            span,
        },
    })
}

fn checked_i64(rd: &mut Rd<'_>, v: Option<i128>, at: Span) -> R<i64> {
    v.and_then(|v| i64::try_from(v).ok())
        .ok_or_else(|| Unsup::new(at.text(rd.src), at, "a number outside 64 bits").into())
}

fn within(a: Num, t: Num) -> bool {
    a.lo >= t.lo && a.hi <= t.hi
}

/// The value stored into a place of type `target`: a literal at the place's scale, a number inside
/// its interval, a `bool` for `bool`; else `R25001`, `R25009`, `Q25505` or `R25301`.
fn store(rd: &mut Rd<'_>, opd: Opd, target: Ty, at: Span) -> R<Expr> {
    let text = at.text(rd.src).to_owned();
    match (opd, target) {
        (Opd::Typed(e, Ty::Bool), Ty::Bool) => Ok(e),
        (Opd::Lit(l), Ty::Bool) => Err(rd.user_note(
            "R25301",
            at,
            format!("a number `{}` where a `bool` is expected", fmt_lit(l)),
        )),
        (Opd::Typed(_, Ty::Num(_)), Ty::Bool) => Err(rd.user_note(
            "R25301",
            at,
            format!("a number `{text}` where a `bool` is expected"),
        )),
        (Opd::Typed(_, Ty::Bool), Ty::Num(_)) => Err(rd.user_note(
            "R25301",
            at,
            format!("a `bool` `{text}` where a number is expected"),
        )),
        (Opd::Lit(l), Ty::Num(t)) => {
            if t.dec > 0 && !l.pct {
                return Err(unitless_pct(rd, at, &text));
            }
            let Some(m) = l.at_scale(t.frac, t.dec) else {
                return Err(rd.user_note(
                    "R25009",
                    at,
                    format!(
                        "{text} is not exact at scale {}; write {text}.to(<type>, .round)",
                        scale_text(t)
                    ),
                ));
            };
            let m = checked_i64(rd, Some(m), at)?;
            if m < t.lo || m > t.hi {
                return Err(rd.user_note(
                    "R25001",
                    at,
                    format!(
                        "{text} is outside {}..={}; write .to(<type>, .sat)",
                        t.lo, t.hi
                    ),
                ));
            }
            Ok(Expr::Const(m))
        }
        (Opd::Typed(e, Ty::Num(a)), Ty::Num(t)) => {
            match scale_den(a).cmp(&scale_den(t)) {
                // N14-L770: two decimal scales that differ are `Q25505` in both directions
                std::cmp::Ordering::Greater if a.dec > 0 && t.dec > 0 => {
                    return Err(rd.user_note(
                        "Q25505",
                        at,
                        format!(
                            "`{text}` has scale {} and the place {}; write .to(<type>, .round)",
                            scale_text(a),
                            scale_text(t)
                        ),
                    ));
                }
                std::cmp::Ordering::Greater => {
                    return Err(rd.user_note(
                        "R25009",
                        at,
                        format!(
                            "`{text}` has scale {} and the place {}; write .to(<type>, .round)",
                            scale_text(a),
                            scale_text(t)
                        ),
                    ));
                }
                std::cmp::Ordering::Less => {
                    return Err(rd.user_note(
                        "Q25505",
                        at,
                        format!(
                            "`{text}` has scale {} and the place {}; write .to(<type>)",
                            scale_text(a),
                            scale_text(t)
                        ),
                    ));
                }
                std::cmp::Ordering::Equal => {}
            }
            if !within(a, t) {
                return Err(rd.user_note(
                    "R25001",
                    at,
                    format!(
                        "`{text}` is {}..={}, outside {}..={}; write .to(<type>, .wrap), \
                         .to(<type>, .sat) or .to(<type>, .trap)",
                        a.lo, a.hi, t.lo, t.hi
                    ),
                ));
            }
            Ok(e)
        }
    }
}

fn fmt_lit(l: Lit) -> String {
    if l.dec == 0 {
        l.mant.to_string()
    } else {
        format!("{}e-{}", l.mant, l.dec)
    }
}

/// A literal from a number value; a quantity with a unit is not read here.
fn lit_of(rd: &Rd<'_>, v: &Val) -> R<Option<Lit>> {
    match &v.v {
        V::Int(n) => Ok(Some(Lit::whole(i128::from(*n)))),
        V::Qty(t) => {
            let mut digits: String = t.chars().filter(|c| *c != '_').collect();
            // a `%` literal is the same exact decimal over 100: `37.5%` is `375 / 10^3`; the written
            // places stay (`69%`, `69.0%` and `69.00%` are one value at three scales, N14-L492)
            let pct = digits.ends_with('%');
            if pct {
                digits.pop();
            }
            if !digits.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
                return Err(Unsup::new(
                    t.clone(),
                    v.span,
                    format!("the quantity `{t}` in a task body; this toolchain reads {EXPR}"),
                )
                .into());
            }
            let (whole, fracpart) = digits.split_once('.').unwrap_or((&digits, ""));
            let dec = u32::try_from(fracpart.len()).unwrap_or(u32::MAX) + if pct { 2 } else { 0 };
            let mant: Option<i128> = format!("{whole}{fracpart}").parse().ok();
            match mant {
                Some(mant) if dec <= 18 => Ok(Some(Lit { mant, dec, pct })),
                _ => Err(Unsup::new(
                    t.clone(),
                    v.span,
                    "a decimal literal with more than 18 digits after the point",
                )
                .into()),
            }
        }
        _ => {
            let _ = rd;
            Ok(None)
        }
    }
}

fn lit_ops(l: Lit, r: Lit, op: BinOp) -> Option<Lit> {
    let d = l.dec.max(r.dec);
    let pct = l.pct || r.pct;
    let up = |x: Lit| x.mant.checked_mul(10_i128.pow(d - x.dec));
    Some(match op {
        BinOp::Add => Lit {
            mant: up(l)?.checked_add(up(r)?)?,
            dec: d,
            pct,
        },
        BinOp::Sub => Lit {
            mant: up(l)?.checked_sub(up(r)?)?,
            dec: d,
            pct,
        },
        BinOp::Mul => Lit {
            mant: l.mant.checked_mul(r.mant)?,
            dec: l.dec + r.dec,
            pct,
        },
    })
}

impl Cx<'_> {
    /// The operand a value is: a literal, or a typed expression.
    fn operand(&self, rd: &mut Rd<'_>, v: &Val) -> R<Opd> {
        match &v.v {
            V::Word(w) if w == "true" => Ok(Opd::Typed(Expr::Bool(true), Ty::Bool)),
            V::Word(w) if w == "false" => Ok(Opd::Typed(Expr::Bool(false), Ty::Bool)),
            V::Word(w) => match self.lookup(w) {
                Some((e, t)) => Ok(Opd::Typed(e, t)),
                None if let Some((i, ty)) = self.shared_param(w) => {
                    if self.locked.contains(&i) {
                        Ok(Opd::Typed(Expr::Shared { param: i, ty }, ty))
                    } else {
                        Err(Self::outside_lock(rd, (w, i), v.span))
                    }
                }
                None if self.bind(w).is_some() => Err(Unsup::new(
                    w.as_str(),
                    v.span,
                    format!(
                        "`{w}` is a handle value, not a number; this toolchain reads it only as \
                         a call argument"
                    ),
                )
                .into()),
                None if let Some(b) = rd.bool_consts.iter().rev().find(|(n, _)| n == w) => {
                    Ok(Opd::Typed(Expr::Bool(b.1), Ty::Bool))
                }
                None if let Some((m, frac)) = rd.bconsts.scalar(w) => Ok(Opd::Typed(
                    Expr::Const(m),
                    Ty::Num(Num {
                        lo: m,
                        hi: m,
                        frac,
                        dec: 0,
                    }),
                )),
                None => Err(rd.unresolved(w, v.span)),
            },
            V::Int(_) | V::Qty(_) => match lit_of(rd, v)? {
                Some(l) => Ok(Opd::Lit(l)),
                None => Err(rd.unsupported_val_as(v, EXPR).into()),
            },
            V::Not(inner) => {
                let o = self.operand(rd, inner)?;
                Ok(Opd::Typed(
                    Expr::Not(Box::new(store(rd, o, Ty::Bool, inner.span)?)),
                    Ty::Bool,
                ))
            }
            V::Neg(inner) => match self.operand(rd, inner)? {
                Opd::Lit(l) => Ok(Opd::Lit(Lit { mant: -l.mant, ..l })),
                Opd::Typed(e, Ty::Num(n)) => {
                    u32_operand(rd, n, inner.span)?;
                    let r = Num {
                        lo: -n.hi,
                        hi: -n.lo,
                        frac: n.frac,
                        dec: n.dec,
                    };
                    Ok(Opd::Typed(
                        Expr::Neg(Box::new(e)),
                        checked_num(rd, r, v.span)?,
                    ))
                }
                Opd::Typed(..) => Err(rd.user_note(
                    "R25301",
                    inner.span,
                    "a `bool` where a number is expected".to_owned(),
                )),
            },
            V::Binary(op, at, l, r) => self.binary(rd, op, *at, l, r, v.span),
            V::Method(inner, name, Some(args)) if name == "to" => self.convert(rd, inner, args, v),
            // `<p>.read()` on a `shared T` parameter: one load of the object, in or out of a `lock`
            V::Call(segs, args)
                if let [p, m] = segs.as_slice()
                    && ops::find(Recv::Shared, m).is_some()
                    && let Some((param, ty)) = self.shared_param(p) =>
            {
                if args.is_empty() {
                    Ok(Opd::Typed(Expr::Shared { param, ty }, ty))
                } else {
                    Err(Unsup::new(
                        "read",
                        v.span,
                        format!("`{p}.read(..)`; the read of a `shared` value takes no arguments"),
                    )
                    .into())
                }
            }
            V::Call(segs, args) if segs.len() == 1 && is_kernel(&segs[0]) => {
                self.kernel(rd, &segs[0], args, v)
            }
            // `x.to(..)` reads as a path call
            V::Call(segs, args) if segs.len() == 2 && segs[1] == "to" => {
                let end = v.span.start + u32::try_from(segs[0].len()).unwrap_or(0);
                let inner = Val {
                    v: V::Word(segs[0].clone()),
                    span: Span::new(v.span.start, end),
                };
                self.convert(rd, &inner, args, v)
            }
            _ => Err(rd.unsupported_val_as(v, EXPR).into()),
        }
    }

    #[allow(clippy::too_many_lines)] // one arm per operator; grew by the decimal-scale rules
    // frob:accept DUP002 because="the operator tables map spellings to distinct enums of different crates; they are tables, not logic; drop when frob ~ZQQAAW6 ships"
    fn binary(
        &self,
        rd: &mut Rd<'_>,
        op: &str,
        at: Span,
        lhs: &Val,
        rhs: &Val,
        whole: Span,
    ) -> R<Opd> {
        if matches!(op, "+|" | "-|" | "*|" | "+%" | "-%") {
            return self.clamped(rd, op, at, (lhs, rhs), whole);
        }
        let (left, right) = (self.operand(rd, lhs), self.operand(rd, rhs));
        let (left, right) = (left?, right?);
        if op == "and" || op == "or" {
            return Self::logic(rd, op, (left, right), (lhs.span, rhs.span));
        }
        if let Some(kind) = DivKind::of(op) {
            return Self::quotient(rd, kind, at, (lhs.span, rhs.span, whole), (left, right));
        }
        let bin = match op {
            "+" => Some(BinOp::Add),
            "-" => Some(BinOp::Sub),
            "*" => Some(BinOp::Mul),
            _ => None,
        };
        let cmp = match op {
            "==" => Some(CmpOp::Eq),
            "!=" => Some(CmpOp::Ne),
            "<" => Some(CmpOp::Lt),
            "<=" => Some(CmpOp::Le),
            ">" => Some(CmpOp::Gt),
            ">=" => Some(CmpOp::Ge),
            _ => None,
        };
        if bin.is_none() && cmp.is_none() {
            return Err(Unsup::new(
                op,
                at,
                format!(
                    "`{op}` in `{}`; this toolchain reads {EXPR}",
                    whole.text(rd.src)
                ),
            )
            .into());
        }
        if let (Opd::Lit(lx), Opd::Lit(ly)) = (&left, &right) {
            if let Some(kind) = bin {
                return lit_ops(*lx, *ly, kind)
                    .map(Opd::Lit)
                    .ok_or_else(|| Unsup::new(op, at, "a literal outside 128 bits").into());
            }
            return Err(Unsup::new(op, at, "a comparison of two literals").into());
        }
        let mul = bin == Some(BinOp::Mul);
        let (ea, na, eb, nb) = pair_typed(rd, left, right, mul, (lhs.span, rhs.span))?;
        if let Some(cmp_op) = cmp {
            if scale_den(na) != scale_den(nb) {
                return Err(mixed(rd, whole, na, nb));
            }
            return compare(rd, cmp_op, (ea, na), (eb, nb), whole);
        }
        let kind = bin.unwrap_or(BinOp::Add);
        let res = match kind {
            BinOp::Add | BinOp::Sub if scale_den(na) != scale_den(nb) => {
                return Err(mixed(rd, whole, na, nb));
            }
            BinOp::Add => Num {
                lo: na.lo + nb.lo,
                hi: na.hi + nb.hi,
                frac: na.frac,
                dec: na.dec,
            },
            BinOp::Sub => Num {
                lo: na.lo - nb.hi,
                hi: na.hi - nb.lo,
                frac: na.frac,
                dec: na.dec,
            },
            BinOp::Mul => {
                let corners = [
                    (na.lo, nb.lo),
                    (na.lo, nb.hi),
                    (na.hi, nb.lo),
                    (na.hi, nb.hi),
                ]
                .map(|(x, y)| x.checked_mul(y));
                let Some(corners) = corners.into_iter().collect::<Option<Vec<i64>>>() else {
                    return Err(Unsup::new(
                        whole.text(rd.src),
                        whole,
                        "a product past 63 bits; this toolchain computes in 32 bits",
                    )
                    .into());
                };
                let frac = na.frac + nb.frac;
                if frac > 30 {
                    return Err(Unsup::new(
                        whole.text(rd.src),
                        whole,
                        "a product whose scale is over 2^-30",
                    )
                    .into());
                }
                let dec = na.dec + nb.dec;
                if dec > 18 {
                    return Err(Unsup::new(
                        whole.text(rd.src),
                        whole,
                        "a product whose decimal scale is over 10^-18",
                    )
                    .into());
                }
                Num {
                    lo: corners.iter().copied().min().unwrap_or(0),
                    hi: corners.iter().copied().max().unwrap_or(0),
                    frac,
                    dec,
                }
            }
        };
        let ty = exact_num(rd, res, whole)?;
        Ok(Opd::Typed(Expr::Bin(kind, Box::new(ea), Box::new(eb)), ty))
    }

    /// `a +| b`, `a -| b` (saturating) and `a +% b`, `a -% b` (wrapping): the exact sum or difference
    /// converted into the type of `a` (3.1 rule 8, N14-L489). `a` must be typed, and a wrap needs a
    /// machine width.
    fn clamped(
        &self,
        rd: &mut Rd<'_>,
        op: &str,
        at: Span,
        (lhs, rhs): (&Val, &Val),
        whole: Span,
    ) -> R<Opd> {
        let Opd::Typed(_, Ty::Num(to)) = self.operand(rd, lhs)? else {
            return Err(Unsup::new(
                op,
                at,
                format!(
                    "`{op}` with a literal or `bool` left operand; its result has the type of the left operand, so this toolchain reads a typed number there"
                ),
            )
            .into());
        };
        let wrapping = op.ends_with('%');
        if wrapping && !machine_width(to) {
            return Err(Unsup::new(
                op,
                at,
                format!(
                    "`{op}` into {}..={}; this toolchain wraps into `i8 i16 i32 u8 u16 u32` only",
                    to.lo, to.hi
                ),
            )
            .into());
        }
        if op == "*|" {
            self.sat_product_in_63_bits(rd, (lhs, rhs), whole)?;
        }
        let Opd::Typed(e, Ty::Num(from)) = self.binary(rd, &op[..1], at, lhs, rhs, whole)? else {
            return Err(Unsup::new(op, at, format!("`{op}` of two literals")).into());
        };
        let cv = Conv {
            to,
            round: None,
            range: Some(if wrapping {
                RangeMode::Wrap
            } else {
                RangeMode::Sat
            }),
            unbuilt: None,
        };
        conv_num(rd, e, from, whole, whole.text(rd.src), cv)
    }

    /// `a *| b` needs its exact product held in 63 bits: a corner of the operand intervals past
    /// them is `Q25515 sat_product_past_63_bits`, never wrapped (3.1 rule 8, card C3.10).
    fn sat_product_in_63_bits(
        &self,
        rd: &mut Rd<'_>,
        (lhs, rhs): (&Val, &Val),
        whole: Span,
    ) -> R<()> {
        let (left, right) = (self.operand(rd, lhs)?, self.operand(rd, rhs)?);
        if matches!((&left, &right), (Opd::Lit(_), Opd::Lit(_))) {
            return Ok(());
        }
        let (_, na, _, nb) = pair_typed(rd, left, right, true, (lhs.span, rhs.span))?;
        let past = [
            (na.lo, nb.lo),
            (na.lo, nb.hi),
            (na.hi, nb.lo),
            (na.hi, nb.hi),
        ]
        .into_iter()
        .any(|(x, y)| x.checked_mul(y).is_none());
        if past {
            return Err(rd.user_note(
                "Q25515",
                whole,
                format!(
                    "`{}`: the exact product of {}..={} and {}..={} has interval corners past 63 bits; \
                     narrow an operand with `.to` and a mode or give it an interval",
                    whole.text(rd.src),
                    na.lo,
                    na.hi,
                    nb.lo,
                    nb.hi
                ),
            ));
        }
        Ok(())
    }

    /// `sqrt(x)`, `sin(t)`, `cos(t)`: integer kernels with a stated error (lithos 14.5.4).
    /// `sin` and `cos` take a `rot2<u16>` angle, 65536 to the turn, and give Q15 with an error of
    /// at most 2 LSB; `sqrt` takes a non-negative number and rounds toward zero at the finest scale
    /// the 32-bit body holds, so its error is below one unit of the result.
    fn kernel(
        &self,
        rd: &mut Rd<'_>,
        name: &str,
        args: &[super::tree::Arg],
        whole: &Val,
    ) -> R<Opd> {
        let [arg] = args else {
            return Err(Unsup::new(name, whole.span, format!("`{name}` takes one value")).into());
        };
        let (e, n) = match self.operand(rd, &arg.val)? {
            Opd::Lit(l) if name == "sqrt" => return sqrt_literal(rd, l, whole.span),
            Opd::Lit(_) => {
                return Err(Unsup::new(
                    name,
                    arg.val.span,
                    format!("`{name}` of a literal angle; this toolchain reads a typed angle"),
                )
                .into());
            }
            Opd::Typed(e, Ty::Num(n)) => {
                u32_operand(rd, n, arg.val.span)?;
                if n.dec != 0 {
                    return Err(not_built_dec(name, arg.val.span, "a kernel"));
                }
                (e, n)
            }
            Opd::Typed(..) => {
                return Err(rd.user_note(
                    "R25301",
                    arg.val.span,
                    "a `bool` where a number is expected".to_owned(),
                ));
            }
        };
        if name == "sqrt" {
            if n.lo < 0 {
                return Err(Unsup::new(
                    name,
                    arg.val.span,
                    "the argument of `sqrt` may be negative; this toolchain reads a non-negative interval",
                )
                .into());
            }
            // the finest result scale g with `hi << (2g - f)` inside 32 unsigned bits
            let f = i64::from(n.frac);
            let fits = |g: i64| (n.hi << (2 * g - f)) <= i64::from(u32::MAX);
            let mut g = (f + 1) / 2;
            while g < 30 && fits(g + 1) {
                g += 1;
            }
            let shift = u8::try_from(2 * g - f).unwrap_or(0);
            let root = |m: i64| {
                i64::try_from(isqrt_wide(u128::try_from(m << shift).unwrap_or(0))).unwrap_or(0)
            };
            let ty = checked_num(
                rd,
                Num {
                    lo: root(n.lo),
                    hi: root(n.hi),
                    frac: u8::try_from(g).unwrap_or(0),
                    dec: 0,
                },
                whole.span,
            )?;
            return Ok(Opd::Typed(
                Expr::Kernel(Kernel::Sqrt { shift }, Box::new(e)),
                ty,
            ));
        }
        if n.frac != 0 || n.lo < 0 || n.hi > 65535 {
            return Err(Unsup::new(
                name,
                arg.val.span,
                format!("`{name}` takes a `rot2<u16>` angle, a whole number in 0..=65535"),
            )
            .into());
        }
        let k = if name == "sin" {
            Kernel::Sin
        } else {
            Kernel::Cos
        };
        Ok(Opd::Typed(
            Expr::Kernel(k, Box::new(e)),
            Ty::Num(Num {
                lo: -32768,
                hi: 32768,
                frac: 15,
                dec: 0,
            }),
        ))
    }

    /// `a and b`, `a or b`: two `bool` operands (a number is `R25301`), both pure.
    fn logic(
        rd: &mut Rd<'_>,
        op: &str,
        (left, right): (Opd, Opd),
        (ls, rs): (Span, Span),
    ) -> R<Opd> {
        let (a, b) = (
            Box::new(store(rd, left, Ty::Bool, ls)?),
            Box::new(store(rd, right, Ty::Bool, rs)?),
        );
        let e = if op == "or" {
            Expr::Or(a, b)
        } else {
            Expr::And(a, b)
        };
        Ok(Opd::Typed(e, Ty::Bool))
    }

    /// `a /_ b`, `a /^ b`, `a /~ b`, `a % b`, and the bare `/` that is `Q25304`.
    fn quotient(
        rd: &mut Rd<'_>,
        kind: DivKind,
        at: Span,
        (ls, rs, whole): (Span, Span, Span),
        (left, right): (Opd, Opd),
    ) -> R<Opd> {
        let DivKind::Op(op) = kind else {
            return Err(rd.user_note(
                "Q25304",
                at,
                format!(
                    "a bare `/` in `{}`; write `/_` (floor), `/^` (ceil) or `/~` (nearest)",
                    whole.text(rd.src)
                ),
            ));
        };
        if let (Opd::Lit(a), Opd::Lit(b)) = (&left, &right) {
            return lit_quotient(rd, *a, *b, op, at);
        }
        let (ea, na, eb, nb) = pair(rd, left, right, true, (ls, rs))?;
        if na.dec != 0 || nb.dec != 0 {
            return Err(not_built_dec(
                whole.text(rd.src),
                whole,
                "a quotient or remainder",
            ));
        }
        if nb.lo <= 0 && nb.hi >= 0 {
            return Err(rd.user_note(
                "Q45301",
                rs,
                format!(
                    "the divisor `{}` is {}..={} and may be zero; make its interval exclude 0",
                    rs.text(rd.src),
                    nb.lo,
                    nb.hi
                ),
            ));
        }
        match op {
            DivOp::Modulo => {
                if na.frac != nb.frac {
                    return Err(mixed(rd, whole, na, nb));
                }
                let ty = checked_num(rd, rem_range(na, nb), whole)?;
                Ok(Opd::Typed(Expr::Rem(Box::new(ea), Box::new(eb)), ty))
            }
            DivOp::Round(mode) => {
                let shifted = Num {
                    lo: na.lo << nb.frac,
                    hi: na.hi << nb.frac,
                    frac: na.frac,
                    dec: 0,
                };
                checked_num(rd, shifted, ls)?;
                let ty = checked_num(rd, div_range(na, nb, mode), whole)?;
                Ok(Opd::Typed(
                    Expr::Div {
                        mode,
                        num: Box::new(ea),
                        den: Box::new(eb),
                        shift: nb.frac,
                    },
                    ty,
                ))
            }
        }
    }

    /// `<value>.to(<type>, <word>, ..)`.
    fn convert(&self, rd: &mut Rd<'_>, inner: &Val, args: &[super::Arg], v: &Val) -> R<Opd> {
        let cv = conv_target(rd, args, v)?;
        let src_text = inner.span.text(rd.src).to_owned();
        match self.operand(rd, inner)? {
            Opd::Lit(lit) => conv_lit(rd, lit, inner.span, &src_text, cv),
            Opd::Typed(e, Ty::Num(from)) => conv_num(rd, e, from, v.span, &src_text, cv),
            Opd::Typed(..) => Err(rd.user_note(
                "R25301",
                inner.span,
                "a `bool` where a number is expected".to_owned(),
            )),
        }
    }
}

/// The target of a conversion and its words.
#[derive(Clone, Copy)]
struct Conv {
    to: Num,
    round: Option<Round>,
    range: Option<RangeMode>,
    /// `.trap` or `.check`: no range word is built for them; on a pct it is `Q25517` (N14-L771).
    unbuilt: Option<(&'static str, Span)>,
}

/// The target type and words of `.to(<type>, <word>, ..)`.
fn conv_target(rd: &mut Rd<'_>, args: &[super::Arg], v: &Val) -> R<Conv> {
    let Some(first) = args.first().filter(|arg| arg.name.is_none()) else {
        return Err(Unsup::new(".to", v.span, "`.to(..)` without a type").into());
    };
    let text = match &first.val.v {
        V::Word(w) | V::Ty(w) => w.clone(),
        _ => first.val.span.text(rd.src).to_owned(),
    };
    // `u32` is a conversion target only here (N14-L487); `ty_of_text` still refuses it elsewhere
    let target = if text == "u32" {
        Some(Ty::Num(U32))
    } else {
        // a `.to(int<a..=b>, ..)` target stays inside `i32`: the wide intervals are `u32` alone
        int_range(&text)
            .filter(|n| n.hi <= I32_HI)
            .map(Ty::Num)
            .or_else(|| ty_of_text(&text))
    };
    if target.is_none()
        && let Some(stop) = misfit_stop(rd, first.val.span, &text)
    {
        return Err(stop);
    }
    let Some(Ty::Num(to)) = target else {
        return Err(Unsup::new(
            text.clone(),
            first.val.span,
            format!("`.to({text}, ..)`; this toolchain converts to an integer or a `fixed` type"),
        )
        .into());
    };
    let (mut round, mut range, mut unbuilt) = (None, None, None);
    for arg in &args[1..] {
        let V::Dot(w) = &arg.val.v else {
            return Err(rd
                .unsupported_val_as(&arg.val, "a rounding or range word `.round`")
                .into());
        };
        match w.as_str() {
            "floor" => round = Some(Round::Floor),
            "ceil" => round = Some(Round::Ceil),
            "trunc" => round = Some(Round::Trunc),
            "round" => round = Some(Round::Nearest),
            "sat" => range = Some(RangeMode::Sat),
            "wrap" => range = Some(RangeMode::Wrap),
            "trap" => unbuilt = Some(("trap", arg.val.span)),
            "check" => unbuilt = Some(("check", arg.val.span)),
            other => {
                return Err(Unsup::new(
                    other,
                    arg.val.span,
                    format!(
                        "the word `.{other}`; this toolchain reads `.floor .ceil .trunc .round` \
                         and `.sat .wrap`"
                    ),
                )
                .into());
            }
        }
    }
    Ok(Conv {
        to,
        round,
        range,
        unbuilt,
    })
}

/// A literal converted: the mantissa at the target's scale, rounded and ranged as written.
fn conv_lit(rd: &mut Rd<'_>, l: Lit, at: Span, src_text: &str, cv: Conv) -> R<Opd> {
    let Conv {
        to,
        round,
        range,
        unbuilt,
    } = cv;
    unbuilt_word(rd, unbuilt, to.dec > 0 || l.pct, at)?;
    if to.dec > 0 && !l.pct {
        return Err(unitless_pct(rd, at, src_text));
    }
    if range == Some(RangeMode::Wrap) && (to.dec > 0 || l.pct) {
        return Err(wrap_on_decimal(rd, at));
    }
    let m = match (l.at_scale(to.frac, to.dec), round) {
        (Some(m), _) => m,
        (None, Some(mode)) => l.rounded_scale(to.frac, to.dec, mode).unwrap_or(0),
        (None, None) => {
            return Err(rd.user_note(
                "R25009",
                at,
                format!(
                    "{src_text} is not exact at scale {}; write .round, .floor, .ceil or .trunc",
                    scale_text(to)
                ),
            ));
        }
    };
    let m = checked_i64(rd, Some(m), at)?;
    let m = match range {
        _ if (to.lo..=to.hi).contains(&m) => m,
        Some(RangeMode::Sat) => m.clamp(to.lo, to.hi),
        Some(RangeMode::Wrap) => wrap(m, to),
        None => {
            return Err(rd.user_note(
                "R25001",
                at,
                format!(
                    "{src_text} is outside {}..={}; write .sat or .wrap",
                    to.lo, to.hi
                ),
            ));
        }
    };
    Ok(Opd::Typed(Expr::Const(m), Ty::Num(to)))
}

/// `.trap` and `.check` build for no scale: on a decimal (`pct`) scale `Q25517 pct_form_not_built`
/// (N14-L771), elsewhere an unsupported word as before.
fn unbuilt_word(
    rd: &mut Rd<'_>,
    unbuilt: Option<(&'static str, Span)>,
    decimal: bool,
    at: Span,
) -> R<()> {
    let Some((w, sp)) = unbuilt else {
        return Ok(());
    };
    if decimal {
        let call = at.text(rd.src).trim().to_owned();
        return Err(rd.user_note(
            "Q25517",
            at,
            format!(
                "`{call}` uses `.{w}` over a decimal scale (`pct`), which is not built; write .sat \
                 to clamp, or `.to(<fixed type>)` for a binary scale"
            ),
        ));
    }
    Err(Unsup::new(
        w,
        sp,
        format!(
            "the word `.{w}`; this toolchain reads `.floor .ceil .trunc .round` and `.sat .wrap`"
        ),
    )
    .into())
}

/// `Q25517 pct_form_not_built`: a `.wrap` conversion touching a decimal (`pct`) scale (N14-L584).
/// The note names the conversion as written and the two forms that are built.
fn wrap_on_decimal(rd: &mut Rd<'_>, at: Span) -> Stop {
    let call = at.text(rd.src).trim().to_owned();
    rd.user_note(
        "Q25517",
        at,
        format!(
            "`{call}` wraps over a decimal scale (`pct`), which is not built; write .sat to clamp, \
             or a rounding word (.round .floor .ceil) with .sat"
        ),
    )
}

/// A typed number converted: the scale first, then the range word.
fn conv_num(rd: &mut Rd<'_>, e: Expr, from: Num, at: Span, src_text: &str, cv: Conv) -> R<Opd> {
    let Conv {
        to,
        round,
        range,
        unbuilt,
    } = cv;
    unbuilt_word(rd, unbuilt, from.dec != 0 || to.dec != 0, at)?;
    if range == Some(RangeMode::Wrap) && (from.dec != 0 || to.dec != 0) {
        return Err(wrap_on_decimal(rd, at));
    }
    if from.dec != 0 || to.dec != 0 {
        return conv_dec(rd, e, from, at, src_text, cv);
    }
    let wide = from.hi > I32_HI || to.hi > I32_HI;
    if wide && (from.frac != 0 || to.frac != 0) {
        return Err(Unsup::new(
            at.text(rd.src),
            at,
            "a `u32` conversion that also changes the scale; this toolchain converts `i32` and `u32` at scale 2^0 only"
                .to_owned(),
        )
        .into());
    }
    if wide && from.hi > I32_HI {
        // the one wide source is a whole `u32`, and the only targets are `i32` and `u32`
        if from.lo < 0 || !(to == U32 || (to.lo == I32_LO && to.hi == I32_HI)) {
            return Err(Unsup::new(
                at.text(rd.src),
                at,
                format!(
                    "a `u32` value ({}..={}) converted to {}..={}; this toolchain converts it to `i32` or `u32` only",
                    from.lo, from.hi, to.lo, to.hi
                ),
            )
            .into());
        }
    } else {
        u32_operand(rd, from, at)?;
    }
    let coarser = to.frac < from.frac;
    if coarser && round.is_none() {
        return Err(rd.user_note(
            "R25009",
            at,
            format!(
                "`{src_text}` has scale 2^-{} and the target 2^-{}; write .round, \
                     .floor, .ceil or .trunc",
                from.frac, to.frac
            ),
        ));
    }
    let (lo, hi) = if coarser {
        let d = from.frac - to.frac;
        let mode = round.unwrap_or(Round::Floor);
        (shift_right(from.lo, d, mode), shift_right(from.hi, d, mode))
    } else {
        let d = to.frac - from.frac;
        exact_num(
            rd,
            Num {
                lo: from.lo << d,
                hi: from.hi << d,
                frac: to.frac,
                dec: 0,
            },
            at,
        )?;
        (from.lo << d, from.hi << d)
    };
    let contained = lo >= to.lo && hi <= to.hi;
    if !contained && range.is_none() {
        return Err(rd.user_note(
            "R25001",
            at,
            format!(
                "`{src_text}` is {lo}..={hi}, outside {}..={}; write .sat or .wrap",
                to.lo, to.hi
            ),
        ));
    }
    Ok(Opd::Typed(
        Expr::Conv {
            value: Box::new(e),
            from,
            to,
            round: if coarser { round } else { None },
            range: if contained { None } else { range },
        },
        // a conversion that cannot leave `t` keeps the interval it computed
        Ty::Num(if contained {
            Num {
                lo,
                hi,
                frac: to.frac,
                dec: 0,
            }
        } else {
            to
        }),
    ))
}

/// The denominator of the scale of `n`: the value is `m / (2^frac * 10^dec)`. Two numbers share a
/// scale exactly when their denominators are equal (`2^f 10^d = 2^(f+d) 5^d` is unique), and the
/// larger denominator is the finer scale.
fn scale_den(n: Num) -> u128 {
    (1_u128 << n.frac) * 10_u128.pow(u32::from(n.dec))
}

/// The scale of `n` for a message.
fn scale_text(n: Num) -> String {
    match (n.frac, n.dec) {
        (f, 0) => format!("2^-{f}"),
        (0, d) => format!("10^-{d}"),
        (f, d) => format!("2^-{f} * 10^-{d}"),
    }
}

/// `Q25512 percent_sign_missing`: a bare number where a `pct` value is expected.
fn unitless_pct(rd: &mut Rd<'_>, at: Span, text: &str) -> Stop {
    rd.user_note(
        "Q25512",
        at,
        format!("`{text}` is a bare number where a `pct` value is expected; write it with `%` (for example `37.5%`)"),
    )
}

/// A decimal-scale operand in a form this toolchain does not build, refused by name.
fn not_built_dec(form: &str, at: Span, what: &str) -> Stop {
    Unsup::new(
        form,
        at,
        format!("{what} of a `pct` (decimal-scale) value is not built; convert it with `.to(<type>, <rounding word>)` first"),
    )
    .into()
}

fn gcd(a: u128, b: u128) -> u128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// A conversion where either scale is decimal (`pct`): the section 8 rule over the ratio of the
/// two scales, `a/b` in lowest terms. The mantissa is multiplied by `a` (exact) and divided by `b`
/// (`b` = 1 is exact; else a rounding word is written, `R25009`). Built from `Bin` and `Div` nodes,
/// so the mid stage needs no new node.
#[allow(clippy::too_many_lines)] // one conversion, one desugaring per rule of 8.1
fn conv_dec(rd: &mut Rd<'_>, e: Expr, from: Num, at: Span, src_text: &str, cv: Conv) -> R<Opd> {
    let Conv {
        to, round, range, ..
    } = cv;
    let i32_range = |n: Num| n.lo >= I32_LO && n.hi <= I32_HI;
    if !i32_range(from) || !i32_range(to) {
        return Err(not_built_dec(at.text(rd.src), at, "a `u32` conversion"));
    }
    let (sf, st) = (scale_den(from), scale_den(to));
    // to-mantissa = from-mantissa * (st / sf)
    let g = gcd(st, sf);
    let (mul, div) = (st / g, sf / g);
    let (Ok(mul), Ok(div)) = (i64::try_from(mul), i64::try_from(div)) else {
        return Err(Unsup::new(
            at.text(rd.src),
            at,
            "a conversion between scales whose ratio is over 63 bits",
        )
        .into());
    };
    if div > 1 && round.is_none() {
        return Err(rd.user_note(
            "R25009",
            at,
            format!(
                "`{src_text}` has scale {} and the target {}; write .round, .floor or .ceil",
                scale_text(from),
                scale_text(to)
            ),
        ));
    }
    if div > 1 && round == Some(Round::Trunc) {
        return Err(Unsup::new(
            ".trunc",
            at,
            "`.trunc` between decimal scales is not built; write .floor, .ceil or .round",
        )
        .into());
    }
    let up = [
        i128::from(from.lo) * i128::from(mul),
        i128::from(from.hi) * i128::from(mul),
    ];
    if up
        .iter()
        .any(|v| *v < i128::from(I32_LO) || *v > i128::from(I32_HI))
    {
        return Err(Unsup::new(
            at.text(rd.src),
            at,
            format!(
                "an intermediate of {}..={}; this toolchain computes in 32 bits",
                up[0], up[1]
            ),
        )
        .into());
    }
    let mode = match round.unwrap_or(Round::Floor) {
        Round::Ceil => DivMode::Ceil,
        Round::Nearest => DivMode::Nearest,
        _ => DivMode::Floor,
    };
    let (lo, hi) = if div > 1 {
        (
            divide(up[0], i128::from(div), mode),
            divide(up[1], i128::from(div), mode),
        )
    } else {
        (up[0], up[1])
    };
    let (Ok(lo), Ok(hi)) = (i64::try_from(lo), i64::try_from(hi)) else {
        return Err(Unsup::new(at.text(rd.src), at, "a converted interval outside 64 bits").into());
    };
    let contained = lo >= to.lo && hi <= to.hi;
    if !contained && range.is_none() {
        return Err(rd.user_note(
            "R25001",
            at,
            format!(
                "`{src_text}` is {lo}..={hi}, outside {}..={}; write .sat or .wrap",
                to.lo, to.hi
            ),
        ));
    }
    let mut value = e;
    if mul > 1 {
        value = Expr::Bin(BinOp::Mul, Box::new(value), Box::new(Expr::Const(mul)));
    }
    if div > 1 {
        value = Expr::Div {
            mode,
            num: Box::new(value),
            den: Box::new(Expr::Const(div)),
            shift: 0,
        };
    }
    if contained {
        return Ok(Opd::Typed(
            value,
            Ty::Num(Num {
                lo,
                hi,
                frac: to.frac,
                dec: to.dec,
            }),
        ));
    }
    Ok(Opd::Typed(
        Expr::Conv {
            value: Box::new(value),
            from: Num {
                lo,
                hi,
                frac: to.frac,
                dec: to.dec,
            },
            to,
            round: None,
            range,
        },
        Ty::Num(to),
    ))
}

/// Whether `n` is a whole 8, 16 or 32 bit type, signed or not (the intervals a wrap is built for).
fn machine_width(n: Num) -> bool {
    n.frac == 0
        && n.dec == 0
        && [8_u32, 16, 32].into_iter().any(|w| {
            (n.lo == -(1_i64 << (w - 1)) && n.hi == (1_i64 << (w - 1)) - 1)
                || (n.lo == 0 && n.hi == (1_i64 << w) - 1)
        })
}

/// `m` wrapped into the interval of `t` (a power-of-two width, signed or not).
fn wrap(m: i64, t: Num) -> i64 {
    let span = t.hi - t.lo + 1;
    (m - t.lo).rem_euclid(span) + t.lo
}

/// `x >> d` with the rounding of `mode`; each is monotone, so it maps interval ends to ends.
fn shift_right(x: i64, d: u8, mode: Round) -> i64 {
    let p = 1_i64 << d;
    match mode {
        Round::Floor => x >> d,
        Round::Ceil => -((-x) >> d),
        Round::Trunc => x / p,
        Round::Nearest => {
            let q = (x.abs() + p / 2) >> d;
            if x < 0 { -q } else { q }
        }
    }
}

/// `Q25505 fixed_scales_mixed` for two operands of different scales.
fn mixed(rd: &mut Rd<'_>, whole: Span, a: Num, b: Num) -> Stop {
    rd.user_note(
        "Q25505",
        whole,
        format!(
            "scales {} and {} in one operation; write `.to(<type>)` on each operand to one scale",
            scale_text(a),
            scale_text(b)
        ),
    )
}

/// Two operands as typed numbers: a literal takes the scale of its partner (the least exact scale
/// of its own for `*`), `bool` is `R25301`.
fn pair(
    rd: &mut Rd<'_>,
    a: Opd,
    b: Opd,
    mul: bool,
    spans: (Span, Span),
) -> R<(Expr, Num, Expr, Num)> {
    let (ea, na, eb, nb) = pair_typed(rd, a, b, mul, spans)?;
    u32_operand(rd, na, spans.0)?;
    u32_operand(rd, nb, spans.1)?;
    Ok((ea, na, eb, nb))
}

#[allow(clippy::many_single_char_names)] // two operands `a`, `b` and their parts
fn pair_typed(
    rd: &mut Rd<'_>,
    a: Opd,
    b: Opd,
    mul: bool,
    spans: (Span, Span),
) -> R<(Expr, Num, Expr, Num)> {
    let point = |rd: &mut Rd<'_>, l: Lit, partner: Option<Num>, at: Span| -> R<(Expr, Num)> {
        if partner.is_some_and(|p| p.dec > 0) && !l.pct {
            return Err(unitless_pct(rd, at, at.text(rd.src)));
        }
        // a `%` literal beside a product is a singleton at its written scale
        if partner.is_none() && l.pct {
            let m = checked_i64(rd, Some(l.mant), at)?;
            let dec = u8::try_from(l.dec).unwrap_or(u8::MAX);
            return Ok((
                Expr::Const(m),
                Num {
                    lo: m,
                    hi: m,
                    frac: 0,
                    dec,
                },
            ));
        }
        let (f, d) = match partner {
            Some(p) => (Some(p.frac), p.dec),
            None => (l.exact_frac(), 0),
        };
        let Some(m) = f.and_then(|f| l.at_scale(f, d)) else {
            return Err(rd.user_note(
                "R25009",
                at,
                format!(
                    "{} is not exact at the scale of its operand",
                    at.text(rd.src)
                ),
            ));
        };
        let m = checked_i64(rd, Some(m), at)?;
        Ok((
            Expr::Const(m),
            Num {
                lo: m,
                hi: m,
                frac: f.unwrap_or(0),
                dec: d,
            },
        ))
    };
    let not_num = |rd: &mut Rd<'_>, at: Span| {
        rd.user_note(
            "R25301",
            at,
            "a `bool` where a number is expected".to_owned(),
        )
    };
    match (a, b) {
        (Opd::Typed(ea, Ty::Num(na)), Opd::Typed(eb, Ty::Num(nb))) => Ok((ea, na, eb, nb)),
        (Opd::Typed(_, Ty::Bool), _) => Err(not_num(rd, spans.0)),
        (_, Opd::Typed(_, Ty::Bool)) => Err(not_num(rd, spans.1)),
        (Opd::Typed(ea, Ty::Num(na)), Opd::Lit(l)) => {
            let (eb, nb) = point(rd, l, (!mul).then_some(na), spans.1)?;
            Ok((ea, na, eb, nb))
        }
        (Opd::Lit(l), Opd::Typed(eb, Ty::Num(nb))) => {
            let (ea, na) = point(rd, l, (!mul).then_some(nb), spans.0)?;
            Ok((ea, na, eb, nb))
        }
        (Opd::Lit(_), Opd::Lit(_)) => Err(Unsup::new("literal", spans.0, "two literals").into()),
    }
}

/// The interval of a `u32` `static` or `let`.
const U32: Num = Num {
    lo: 0,
    hi: 4_294_967_295,
    frac: 0,
    dec: 0,
};

/// A value beyond 32 signed bits is no operand of a computation: the body engine compares, adds and
/// converts in 32 signed bits, so a `u32` that may exceed `i32::MAX` is refused by name (N14-L484) until the unsigned lowering exists.
fn u32_operand(rd: &Rd<'_>, n: Num, at: Span) -> R<()> {
    if n.hi > I32_HI || n.lo < I32_LO {
        return Err(Unsup::new(
            at.text(rd.src),
            at,
            format!(
                "a `u32` value ({}..={}) in a comparison, arithmetic or conversion; this toolchain \
                 computes in 32 signed bits and only copies a `u32` between `static`, `let` and a literal",
                n.lo, n.hi
            ),
        )
        .into());
    }
    Ok(())
}

/// `a <op> b` on two numbers of one scale: signed in 32 bits, or unsigned when an operand is a `u32`
/// that may exceed `i32::MAX` (N14-L485). Two words of one kind are the only ones that compare: a
/// negative value against such a `u32`, or a value beyond 32 bits, is refused by name.
fn compare(
    rd: &Rd<'_>,
    op: CmpOp,
    (ea, na): (Expr, Num),
    (eb, nb): (Expr, Num),
    whole: Span,
) -> R<Opd> {
    let unsigned = na.hi > I32_HI || nb.hi > I32_HI;
    let (ea, eb) = (Box::new(ea), Box::new(eb));
    if !unsigned {
        return Ok(Opd::Typed(Expr::Cmp(op, ea, eb), Ty::Bool));
    }
    if na.lo < 0 || nb.lo < 0 || na.hi > U32.hi || nb.hi > U32.hi {
        return Err(Unsup::new(
            whole.text(rd.src),
            whole,
            format!(
                "a comparison of {}..={} with {}..={}; a `u32` compares only with values in \
                 0..=4294967295 (this toolchain compares in 32 signed or 32 unsigned bits)",
                na.lo, na.hi, nb.lo, nb.hi
            ),
        )
        .into());
    }
    Ok(Opd::Typed(Expr::CmpU(op, ea, eb), Ty::Bool))
}

/// The result of `+ - *`: exact, so it must lie inside `i32` or inside `u32` (N14-L486). The 32-bit
/// wrapping add, subtract and multiply of the engine give those exact bits either way; an interval
/// in neither is refused by name, since there is no wider intermediate.
fn exact_num(rd: &mut Rd<'_>, n: Num, at: Span) -> R<Ty> {
    if n.lo >= 0 && n.hi <= U32.hi {
        return Ok(Ty::Num(n));
    }
    checked_num(rd, n, at)
}

fn checked_num(rd: &mut Rd<'_>, n: Num, at: Span) -> R<Ty> {
    if n.lo < I32_LO || n.hi > I32_HI {
        return Err(Unsup::new(
            at.text(rd.src),
            at,
            format!(
                "an intermediate of {}..={}; this toolchain computes in 32 bits",
                n.lo, n.hi
            ),
        )
        .into());
    }
    Ok(Ty::Num(n))
}

/// `sqrt`, `sin` or `cos`: the names this toolchain computes in the body.
pub(super) fn is_kernel(name: &str) -> bool {
    matches!(name, "sqrt" | "sin" | "cos")
}

/// `sqrt` of a written number is read at 2^-24: `floor(sqrt(v) * 2^24) / 2^24`, below one unit
/// of error.
fn sqrt_literal(rd: &mut Rd<'_>, l: Lit, at: Span) -> R<Opd> {
    const SCALE: u8 = 24;
    if l.mant < 0 {
        return Err(Unsup::new("sqrt", at, "the `sqrt` of a negative literal").into());
    }
    // sqrt(m / 10^dec) * 2^24 = sqrt(m * 2^48 / 10^dec)
    let wide = u128::try_from(l.mant).unwrap_or(0) << (2 * u32::from(SCALE));
    let n = wide / 10u128.pow(l.dec);
    let root = isqrt_wide(n);
    let m = checked_i64(rd, i128::try_from(root).ok(), at)?;
    Ok(Opd::Typed(
        Expr::Const(m),
        Ty::Num(Num {
            lo: m,
            hi: m,
            frac: SCALE,
            dec: 0,
        }),
    ))
}

/// `floor(sqrt(n))` of a 128-bit number.
fn isqrt_wide(n: u128) -> u128 {
    let (mut lo, mut hi) = (0u128, 1u128 << 64);
    while lo + 1 < hi {
        let mid = lo.midpoint(hi);
        if mid * mid <= n {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The division family of a `Binary` operator word.
#[derive(Clone, Copy)]
enum DivKind {
    /// `/` on numbers, `Q25304 int_runtime_slash`.
    Bare,
    Op(DivOp),
}

#[derive(Clone, Copy)]
enum DivOp {
    Round(DivMode),
    Modulo,
}

impl DivKind {
    fn of(op: &str) -> Option<DivKind> {
        Some(match op {
            "/" => DivKind::Bare,
            "/_" => DivKind::Op(DivOp::Round(DivMode::Floor)),
            "/^" => DivKind::Op(DivOp::Round(DivMode::Ceil)),
            "/~" => DivKind::Op(DivOp::Round(DivMode::Nearest)),
            "%" => DivKind::Op(DivOp::Modulo),
            _ => return None,
        })
    }
}

/// `n / d` rounded by `mode`, `d != 0`.
fn divide(n: i128, d: i128, mode: DivMode) -> i128 {
    let (q, r) = (n.div_euclid(d), n.rem_euclid(d));
    // div_euclid has a non-negative remainder: `n = q d + r`, `0 <= r < |d|`
    let floor = if d < 0 && r != 0 { q - 1 } else { q };
    let exact = r == 0;
    match mode {
        DivMode::Floor => floor,
        DivMode::Ceil => floor + i128::from(!exact),
        DivMode::Nearest => {
            // the distance of `n / d` above its floor is `fr / |d|`, `fr = n - floor * d` seen
            // positive; ties (twice it equal to `|d|`) go away from zero
            let fr = (n - floor * d).abs();
            let up = match (2 * fr).cmp(&d.abs()) {
                std::cmp::Ordering::Less => false,
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Equal => (n < 0) == (d < 0),
            };
            floor + i128::from(up)
        }
    }
}

/// The exact interval of `(dividend << divisor.frac) / divisor` rounded by `mode`, at the scale of
/// the dividend; the divisor excludes 0. Each of the three forms is monotone in either operand
/// while the divisor keeps one sign.
fn div_range(dividend: Num, divisor: Num, mode: DivMode) -> Num {
    let top = [
        i128::from(dividend.lo) << divisor.frac,
        i128::from(dividend.hi) << divisor.frac,
    ];
    let bottom = [i128::from(divisor.lo), i128::from(divisor.hi)];
    let mut all = top
        .iter()
        .flat_map(|t| bottom.iter().map(|b| divide(*t, *b, mode)));
    let first = all.next().unwrap_or(0);
    let (lo, hi) = all.fold((first, first), |(lo, hi), x| (lo.min(x), hi.max(x)));
    Num {
        lo: i64::try_from(lo).unwrap_or(i64::MIN),
        hi: i64::try_from(hi).unwrap_or(i64::MAX),
        frac: dividend.frac,
        dec: 0,
    }
}

/// The interval of the floor modulo `a % b`, `b` of one sign and not zero.
fn rem_range(a: Num, b: Num) -> Num {
    if b.lo > 0 {
        // a dividend inside `0..b.lo` is its own remainder
        if a.lo >= 0 && a.hi < b.lo {
            return a;
        }
        Num {
            lo: 0,
            hi: b.hi - 1,
            frac: a.frac,
            dec: 0,
        }
    } else {
        Num {
            lo: b.lo + 1,
            hi: 0,
            frac: a.frac,
            dec: 0,
        }
    }
}

/// A quotient of two literals, both whole numbers.
fn lit_quotient(rd: &mut Rd<'_>, num: Lit, den: Lit, op: DivOp, at: Span) -> R<Opd> {
    let whole = |l: Lit| (l.dec == 0).then_some(l.mant);
    let (Some(top), Some(bottom)) = (whole(num), whole(den)) else {
        return Err(Unsup::new(
            at.text(rd.src),
            at,
            "a quotient of literals that are not whole",
        )
        .into());
    };
    if bottom == 0 {
        return Err(rd.user_note("Q45301", at, "a divisor of zero".to_owned()));
    }
    let m = match op {
        DivOp::Round(mode) => divide(top, bottom, mode),
        DivOp::Modulo => {
            let r = top.rem_euclid(bottom);
            if bottom < 0 && r != 0 { r + bottom } else { r }
        }
    };
    Ok(Opd::Lit(Lit::whole(m)))
}

/// `text` with its whitespace dropped, the form every type reader matches on.
pub(super) fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}
