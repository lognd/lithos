//! The call statement and the `match` statement over an outcome, read for stage 3 (lithos 23.1;
//! decisions N14-Q176, N14-M267).
//!
//! `send(1) catch {};`, `send(1) catch return;`, `send(1);` and
//! `match load(k.read()) { ok(v) => show(v), error(e) => {} }` are kept as [`Stmt::Call`] and
//! [`Stmt::Match`]: the callee, how many arguments it gets, what follows it, and for each arm its
//! kind and whether its body is `{}`. The arguments are read by count and by form only (an integer,
//! a bound name or a `<param>.read()`); their types are not checked here, and stage 4 does not
//! lower either statement, so a build refuses them. Stage 3 raises `Q34123
//! error_dropped_on_return` from them.

use crate::ops::{self, Recv};
use regolith_diag::Symbol;
use regolith_syntax::Delim;

use super::body::Cx;
use super::rich::{Check, Pending};
use super::{R, Rd, Tt, V, Val, unsupported_at, value, word};
use crate::outcome::{ArmPattern, TypeError, parse_match};
use crate::types::{Handler, OutcomeArm, OutcomeArmKind, Stmt};

/// The forms read, for a message.
const FORMS: &str = "`<fn>(<args>);`, `<fn>(<args>) catch return;`, `<fn>(<args>) catch {};` or \
                     `match <fn>(<args>) { ok(v) => .., none => .., error(e) => .., error.Name => .., _ => .. }`";

/// Whether the entry is a call statement of a program `fn`: a name, its arguments and at most a
/// `catch` handler.
pub(super) fn is_call(ets: &[Tt<'_>], src: &str) -> bool {
    matches!(ets, [f, Tt::Group(Delim::Paren, ..), ..]
        if word(f, src).is_some_and(|w| w != "match" && !super::body::is_kernel(w)))
}

/// Whether the entry is a `match` statement.
pub(super) fn is_match(ets: &[Tt<'_>], src: &str) -> bool {
    ets.first().and_then(|t| word(t, src)) == Some("match")
}

/// The arguments of the call `ets[..2]`: a count, each argument of a form this reader keeps.
fn args(cx: &Cx<'_>, rd: &mut Rd<'_>, call: &[Tt<'_>], callee: &str) -> R<u32> {
    let v = value(call, rd.src)?;
    let V::Call(_, given) = &v.v else {
        return Err(unsupported_at(call, rd.src, FORMS).into());
    };
    for a in given {
        if a.name.is_some() || !arg_form(cx, &a.val) {
            return Err(rd
                .unsupported_val_as(
                    &a.val,
                    "an argument that is an integer, a bound name or a `<param>.read()`",
                )
                .into());
        }
    }
    let n = u32::try_from(given.len()).unwrap_or(u32::MAX);
    rd.pending.push(Pending {
        at: rd.span(v.span),
        check: Check::Call(Symbol::new(callee), given.len()),
    });
    Ok(n)
}

/// An argument form: an integer, a name a `let` bound or a number of the body, a `<param>.read()`.
fn arg_form(cx: &Cx<'_>, v: &Val) -> bool {
    match &v.v {
        V::Int(_) => true,
        V::Word(w) => cx.bind(w).is_some() || cx.names_a_number(w),
        V::Call(segs, a) => {
            a.is_empty()
                && matches!(segs.as_slice(), [p, m] if ops::find(Recv::Sensor, m).is_some() && cx.param(p).is_some())
        }
        _ => false,
    }
}

/// `<fn>(<args>) [catch return | catch {}]`.
pub(super) fn call_stmt(
    cx: &Cx<'_>,
    rd: &mut Rd<'_>,
    ets: &[Tt<'_>],
    span: regolith_syntax::Span,
) -> R<Stmt> {
    let callee = word(&ets[0], rd.src).unwrap_or_default().to_owned();
    let argc = args(cx, rd, &ets[..2], &callee)?;
    let handler = match &ets[2..] {
        [] => Handler::Absent,
        [c, r] if word(c, rd.src) == Some("catch") && word(r, rd.src) == Some("return") => {
            Handler::Return
        }
        [c, Tt::Block(b)]
            if word(c, rd.src) == Some("catch")
                && b.span
                    .text(rd.src)
                    .trim_matches(['{', '}', ' ', '\t', '\r', '\n'])
                    .is_empty() =>
        {
            Handler::Empty(rd.span(c.span()))
        }
        rest => {
            return Err(unsupported_at(
                rest,
                rd.src,
                "a handler other than `catch return` or `catch {}`",
            )
            .into());
        }
    };
    Ok(Stmt::Call {
        callee: Symbol::new(&callee),
        argc,
        handler,
        span: rd.span(span),
    })
}

/// `match <fn>(<args>) { <arms> }`.
pub(super) fn match_stmt(
    cx: &Cx<'_>,
    rd: &mut Rd<'_>,
    ets: &[Tt<'_>],
    span: regolith_syntax::Span,
) -> R<Stmt> {
    let [_, f, call @ Tt::Group(Delim::Paren, ..), Tt::Block(_)] = ets else {
        return Err(unsupported_at(ets, rd.src, FORMS).into());
    };
    let Some(callee) = word(f, rd.src) else {
        return Err(unsupported_at(ets, rd.src, FORMS).into());
    };
    let callee = callee.to_owned();
    let argc_from = [ets[1].clone(), call.clone()];
    args(cx, rd, &argc_from, &callee)?;
    let text = span.text(rd.src).trim_end().trim_end_matches(';');
    let m = match parse_match(text, span.start) {
        Ok(m) => m,
        Err(TypeError::Refused(f)) => {
            let why = format!("{}: write `{}`", f.slug, f.fixit.as_deref().unwrap_or(""));
            return Err(rd.user_note(f.code, f.span, why));
        }
        Err(_) => {
            return Err(unsupported_at(
                ets,
                rd.src,
                "a `match` whose arms are `ok(v)`, `none`, `error(e)`, `error.Name` or `_`",
            )
            .into());
        }
    };
    let arms = m
        .arms
        .iter()
        .map(|a| OutcomeArm {
            kind: match &a.pattern.kind {
                ArmPattern::Ok(_) => OutcomeArmKind::Ok,
                ArmPattern::None => OutcomeArmKind::None,
                ArmPattern::ErrorAny(_) => OutcomeArmKind::ErrorAny,
                ArmPattern::ErrorMember { name, .. } => {
                    OutcomeArmKind::ErrorMember(Symbol::new(name))
                }
                ArmPattern::Wild => OutcomeArmKind::Wild,
            },
            empty: a.block
                && a.body
                    .text(rd.src)
                    .trim_matches(['{', '}', ' ', '\t', '\r', '\n'])
                    .is_empty(),
            text: Symbol::new(a.span.text(rd.src).trim()),
            at: rd.span(a.pattern.span),
        })
        .collect();
    Ok(Stmt::Match {
        callee: Symbol::new(&callee),
        arms,
        span: rd.span(span),
    })
}
