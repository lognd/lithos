//! `<param>.duty(<value>) commit at <timer>.update;` (quartzite 5.1a rules 7, 10 and 11; decision
//! D15, N14-Q293): the committed write of a duty through a `Pwm` or `Saturating<..>` handle.
//!
//! The reader keeps the form; that the event is the update event of the handle's own timer is
//! checked where the `run` line binds the handle ([`super::task::resolve_run`]), since a task
//! parameter has no timer until then.

use regolith_syntax::Span;

use regolith_diag::Symbol;

use super::body::Cx;
use super::{R, Rd, Tt, V, Val, is_punct, unsupported_at, value, word};
use crate::ops::{self, Recv};
use crate::types::{Let, LetValue, ParamTy, Rich, RunArg, Stmt, Task};

/// The form, for a message.
const FORM: &str = "`<handle>.duty(<duty>) commit at <timer>.update;`";

/// Whether `ets` is a statement of this form: `<word>.duty(..) commit ..`.
pub(super) fn is_duty(ets: &[Tt<'_>], src: &str) -> bool {
    matches!(
        ets,
        [p, dot, m, Tt::Group(_, _, _), c, ..]
            if word(p, src).is_some()
                && is_punct(dot, src, ".")
                && word(m, src).is_some_and(|w| ops::find(Recv::Pwm, w).is_some())
                && word(c, src) == Some("commit")
    )
}

/// The statement; `ets` satisfies [`is_duty`].
pub(super) fn duty_stmt(cx: &mut Cx<'_>, rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> R<Stmt> {
    let [p, _, _, Tt::Group(_, args, _), _, rest @ ..] = ets else {
        return Err(unsupported_at(ets, rd.src, FORM).into());
    };
    let pname = word(p, rd.src).unwrap_or_default();
    let Some((param, decl)) = cx.param(pname).map(|(i, d)| (i, d.ty.clone())) else {
        return Err(rd.unresolved(pname, p.span()));
    };
    if !matches!(decl, ParamTy::Pwm | ParamTy::Saturating(_)) {
        return Err(unsupported_at(
            ets,
            rd.src,
            "`.duty(..) commit at ..` on a `Pwm` or `Saturating<..>` parameter",
        )
        .into());
    }
    let [ev, dot, name] = match rest {
        [a, t, dot, n] if word(a, rd.src) == Some("at") => [t, dot, n],
        _ => return Err(unsupported_at(rest, rd.src, FORM).into()),
    };
    let (Some(timer), true, Some(event)) = (
        word(ev, rd.src),
        is_punct(dot, rd.src, "."),
        word(name, rd.src),
    ) else {
        return Err(unsupported_at(rest, rd.src, FORM).into());
    };
    let at_span = Span::new(ev.span().start, name.span().end);
    let v = value(args, rd.src)?;
    let value = duty_value(cx, rd, &v)?;
    Ok(Stmt::Duty {
        param,
        value,
        timer: regolith_diag::Symbol::new(timer),
        event: regolith_diag::Symbol::new(event),
        at: rd.span(at_span),
        span: rd.span(span),
    })
}

/// The duty: a ratio literal, or a plain value of the handles.
fn duty_value(cx: &Cx<'_>, rd: &mut Rd<'_>, v: &Val) -> R<Rich> {
    match &v.v {
        V::Qty(_) => super::pwm::ratio(rd, v).map(Rich::Ratio),
        _ => super::rich::plain_value(cx, rd, v),
    }
}

/// Every `.duty(..)` statement of `body`, nested ones included.
#[must_use]
pub fn duties(body: &[Stmt]) -> Vec<&Stmt> {
    let mut out = Vec::new();
    for s in body {
        match s {
            Stmt::Duty { .. } => out.push(s),
            Stmt::If { then, els, .. } | Stmt::Branch { then, els, .. } => {
                out.extend(duties(then));
                out.extend(duties(els));
            }
            _ => {}
        }
    }
    out
}

/// The timer a handle value of a top-level `let` writes, and whether it is a `Pwm3`.
fn handle_timer(lets: &[Let], name: &Symbol) -> Option<(Symbol, bool)> {
    match &lets.iter().find(|l| &l.name == name)?.value {
        LetValue::PwmChannel(c) => Some((c.timer.clone(), false)),
        LetValue::Pwm3(p) => match &lets.iter().find(|l| l.name == p.channels[0])?.value {
            LetValue::PwmChannel(c) => Some((c.timer.clone(), true)),
            _ => None,
        },
        _ => None,
    }
}

/// The committed writes of `task` against the handles its `run` line binds (D15, 5.1a rule 11):
/// the handle is a channel (`Pwm`) or a `std.pwm3` (`Saturating<Pwm3>`), and the event is the
/// update event of its own timer's take, else `Q03301 route_none`.
pub(super) fn check_commits(rd: &mut Rd<'_>, task: &Task, args: &[RunArg], lets: &[Let]) {
    for stmt in duties(&task.body) {
        let Stmt::Duty {
            param,
            timer,
            event,
            at,
            ..
        } = stmt
        else {
            continue;
        };
        let Some(RunArg::Handle(h)) = usize::try_from(*param).ok().and_then(|i| args.get(i)) else {
            continue;
        };
        let (decl, name) = match task.params.get(*param as usize) {
            Some(p) => (&p.ty, p.name.as_str()),
            None => continue,
        };
        let Some((own, grouped)) = handle_timer(lets, h) else {
            let note = format!(
                "`{h}` is no PWM channel or `std.pwm3` handle, and `{name}.duty(..)` writes one"
            );
            rd.diag_at("R25301", at.clone(), note);
            continue;
        };
        let wants_group = matches!(decl, ParamTy::Saturating(p) if p.as_str() == "Pwm3");
        if wants_group != grouped {
            let note = format!(
                "`{name}` is `{}`, and the `run` line passes `{h}`, {}",
                decl.spelling(),
                if grouped {
                    "a `std.pwm3` group"
                } else {
                    "one channel"
                }
            );
            rd.diag_at("R25301", at.clone(), note);
            continue;
        }
        let named = lets.iter().find(|l| &l.name == timer);
        let ok = event.as_str() == "update"
            && matches!(named, Some(Let { value: LetValue::PwmTimer(t), .. }) if t.timer == own);
        if !ok {
            let note = format!(
                "`{name}.duty(..)` commits at the update event of the take of `{own}`; \
                 nothing latches this compare at `{timer}.{event}`"
            );
            rd.diag_at("Q03301", at.clone(), note);
        }
    }
}
