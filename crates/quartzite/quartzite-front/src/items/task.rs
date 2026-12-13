//! `task`, `run` and `supervise root` (quartzite 20.1, 21.4), slice subset: parameters of type
//! `Output`, `state` of type `bool`, assignment and `set` statements, `not` and the `bool`
//! literals.

use regolith_diag::Symbol;
use regolith_num::Exact;
use regolith_syntax::{Delim, Span};

use super::policy::word_of;
use super::runtime::boolean;
use super::{Kind, R, Rd, Stop, Tt, V, Val, entry_trees, is_punct, unsupported_at, value, word};
use crate::types::{Expr, FrontDefect, Param, ParamTy, Policy, Root, Run, State, Stmt, Task};

/// A `run` line before its task is resolved.
pub(super) struct RawRun {
    task: Symbol,
    task_span: Span,
    args: Vec<Symbol>,
    every_s: Exact,
    deadline_s: Option<Exact>,
    budget_s: Exact,
    span: Span,
}

impl RawRun {
    /// The task it names.
    pub(super) fn task(&self) -> &Symbol {
        &self.task
    }
}

/// A `supervise root` before its leaves are resolved.
pub(super) struct RawRoot {
    watchdog: Symbol,
    every_s: Exact,
    startup_s: Option<Exact>,
    leaves: Vec<(Symbol, Span)>,
    span: Span,
}

/// `task <name>(<p>: Output, ..) { state ..; <stmt>; .. }`.
pub(super) fn read_task(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<Task> {
    let [_, name, Tt::Group(Delim::Paren, ps, _), Tt::Block(block)] = ts else {
        return Err(unsupported_at(ts.get(2..).unwrap_or_default(), rd.src, "task").into());
    };
    let Some(name) = word(name, rd.src) else {
        return Err(unsupported_at(&ts[1..], rd.src, "task").into());
    };
    let mut params = Vec::new();
    for part in super::tree::split_commas(ps, rd.src) {
        let [n, colon, ty] = part else {
            return Err(
                unsupported_at(part.get(1..).unwrap_or_default(), rd.src, "parameter").into(),
            );
        };
        let (Some(n), true, Some(ty)) = (
            word(n, rd.src),
            is_punct(colon, rd.src, ":"),
            word(ty, rd.src),
        ) else {
            return Err(unsupported_at(part, rd.src, "parameter").into());
        };
        if ty != "Output" {
            return Err(FrontDefect::Unsupported(ty.to_owned()).into());
        }
        let s = Span::new(part[0].span().start, part[2].span().end);
        params.push(Param {
            name: Symbol::new(n),
            ty: ParamTy::Output,
            span: rd.span(s),
        });
    }
    let mut states: Vec<State> = Vec::new();
    let mut body = Vec::new();
    let mut user = false;
    for e in block.entries() {
        let ets = entry_trees(e, rd.src);
        let r = if ets.first().and_then(|t| word(t, rd.src)) == Some("state") {
            if !body.is_empty() {
                return Err(FrontDefect::Unsupported("state after a statement".to_owned()).into());
            }
            state(rd, &ets, e.span).map(|s| states.push(s))
        } else {
            stmt(rd, &ets, e.span, (name, &params), &states).map(|s| body.push(s))
        };
        match r {
            Ok(()) => {}
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    if user {
        return Err(Stop::User);
    }
    Ok(Task {
        name: Symbol::new(name),
        params,
        states,
        body,
        span: rd.span(span),
    })
}

/// `state <name>: bool = <bool>;`.
fn state(rd: &mut Rd<'_>, ets: &[Tt<'_>], span: Span) -> R<State> {
    let [_, n, colon, ty, eq, rest @ ..] = ets else {
        return Err(unsupported_at(ets.get(1..).unwrap_or_default(), rd.src, "state").into());
    };
    let (Some(n), true, Some(ty), true) = (
        word(n, rd.src),
        is_punct(colon, rd.src, ":"),
        word(ty, rd.src),
        is_punct(eq, rd.src, "="),
    ) else {
        return Err(unsupported_at(&ets[1..], rd.src, "state").into());
    };
    if ty != "bool" {
        return Err(FrontDefect::Unsupported(ty.to_owned()).into());
    }
    let v = value(rest, rd.src)?;
    Ok(State {
        name: Symbol::new(n),
        init: boolean(rd, &v)?,
        span: rd.span(span),
    })
}

/// `<state> = <expr>;` or `<param>.set(<expr>);`.
fn stmt(
    rd: &mut Rd<'_>,
    ets: &[Tt<'_>],
    span: Span,
    (task, params): (&str, &[Param]),
    states: &[State],
) -> R<Stmt> {
    // `<alias>.<resource>..<method>(..)`: the task names a board resource instead of a parameter.
    // 20.1 rule 11: `Q34018 context_resource_not_parameter`. Raised here because `Stmt` holds
    // parameters only (IC-QZ), so the name cannot reach stage 3 (ticket ~MSXBHS6).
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
        let args = [("c", task.to_owned()), ("r", r.to_owned())];
        return Err(rd.user("Q34018", span, &args));
    }
    match ets {
        [n, eq, rest @ ..] if is_punct(eq, rd.src, "=") && word(n, rd.src).is_some() => {
            let name = word(n, rd.src).unwrap_or_default();
            let v = value(rest, rd.src)?;
            let target = states.iter().position(|s| s.name.as_str() == name);
            let value = expr(rd, &v, states);
            let Some(i) = target else {
                return Err(rd.unresolved(name, n.span()));
            };
            Ok(Stmt::Assign {
                state: index(i)?,
                value: value?,
                span: rd.span(span),
            })
        }
        [p, dot, m, Tt::Group(Delim::Paren, args, _)]
            if is_punct(dot, rd.src, ".")
                && word(p, rd.src).is_some()
                && word(m, rd.src).is_some() =>
        {
            let (pname, method) = (
                word(p, rd.src).unwrap_or_default(),
                word(m, rd.src).unwrap_or_default(),
            );
            let Some(i) = params.iter().position(|q| q.name.as_str() == pname) else {
                return Err(rd.unresolved(pname, p.span()));
            };
            if method != "set" {
                return Err(FrontDefect::Unsupported(method.to_owned()).into());
            }
            let v = value(args, rd.src)?;
            Ok(Stmt::PinSet {
                param: index(i)?,
                value: expr(rd, &v, states)?,
                span: rd.span(span),
            })
        }
        _ => Err(unsupported_at(ets, rd.src, "statement").into()),
    }
}

fn index(i: usize) -> R<u32> {
    u32::try_from(i).map_err(|_| Stop::Defect(FrontDefect::Internal("index over u32".to_owned())))
}

/// An expression of type `bool`.
fn expr(rd: &mut Rd<'_>, v: &Val, states: &[State]) -> R<Expr> {
    match &v.v {
        V::Word(w) if w == "true" => Ok(Expr::Bool(true)),
        V::Word(w) if w == "false" => Ok(Expr::Bool(false)),
        V::Word(w) => match states.iter().position(|s| s.name.as_str() == w) {
            Some(i) => Ok(Expr::State(index(i)?)),
            None => Err(rd.unresolved(w, v.span)),
        },
        V::Not(inner) => Ok(Expr::Not(Box::new(expr(rd, inner, states)?))),
        _ => Err(rd.unsupported_val(v).into()),
    }
}

/// The `<word> <quantity>` clauses after the head of a `run` or `supervise` line.
fn clauses<'t, 'n>(
    rd: &Rd<'_>,
    ts: &'t [Tt<'n>],
    allowed: &[&str],
) -> R<Vec<(String, &'t Tt<'n>)>> {
    let mut out: Vec<(String, &Tt<'_>)> = Vec::new();
    let mut i = 0;
    while i < ts.len() {
        let Some(w) = word(&ts[i], rd.src) else {
            return Err(unsupported_at(&ts[i..], rd.src, "clause").into());
        };
        if !allowed.contains(&w) || out.iter().any(|(k, _)| k == w) {
            return Err(FrontDefect::Unsupported(w.to_owned()).into());
        }
        let Some(q) = ts.get(i + 1) else {
            return Err(FrontDefect::Unsupported(format!("{w} without a value")).into());
        };
        out.push((w.to_owned(), q));
        i += 2;
    }
    Ok(out)
}

fn clause_qty(rd: &mut Rd<'_>, t: &Tt<'_>) -> R<Exact> {
    let v = value(std::slice::from_ref(t), rd.src)?;
    rd.qty(&v, Kind::Time)
}

/// `run <task>(board.<net>, ..) every <d> [deadline <d>] budget <d>;`.
pub(super) fn read_run(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<RawRun> {
    let [_, t, Tt::Group(Delim::Paren, args, _), rest @ ..] = ts else {
        return Err(unsupported_at(ts.get(2..).unwrap_or_default(), rd.src, "run").into());
    };
    let Some(task) = word(t, rd.src) else {
        return Err(unsupported_at(&ts[1..], rd.src, "run").into());
    };
    let mut nets = Vec::new();
    let mut user = false;
    for a in super::tree::args(args, rd.src)? {
        if a.name.is_some() {
            return Err(FrontDefect::Unsupported("named run argument".to_owned()).into());
        }
        match rd.board_name(&a.val) {
            Ok(n) if rd.board.pin(&n).is_some() => nets.push(n),
            Ok(_) => {
                let text = a.val.span.text(rd.src).to_owned();
                rd.unresolved(&text, a.val.span);
                user = true;
            }
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    let cl = clauses(rd, rest, &["every", "deadline", "budget"])?;
    let mut every = None;
    let mut deadline = None;
    let mut budget = None;
    for (k, t) in cl {
        let q = match clause_qty(rd, t) {
            Ok(q) => q,
            Err(Stop::User) => {
                user = true;
                continue;
            }
            Err(d) => return Err(d),
        };
        match k.as_str() {
            "every" => every = Some(q),
            "deadline" => deadline = Some(q),
            _ => budget = Some(q),
        }
    }
    if user {
        return Err(Stop::User);
    }
    let (Some(every_s), Some(budget_s)) = (every, budget) else {
        return Err(FrontDefect::Unsupported("run without every and budget".to_owned()).into());
    };
    Ok(RawRun {
        task: Symbol::new(task),
        task_span: t.span(),
        args: nets,
        every_s,
        deadline_s: deadline,
        budget_s,
        span,
    })
}

/// `supervise root: Watchdog(board.<w>) every <d> [startup <d>] { leaf <task>; .. }`.
pub(super) fn read_root(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<RawRoot> {
    let [
        _,
        r,
        colon,
        wd,
        Tt::Group(Delim::Paren, wargs, _),
        rest @ ..,
        Tt::Block(block),
    ] = ts
    else {
        return Err(unsupported_at(ts.get(1..).unwrap_or_default(), rd.src, "supervise").into());
    };
    if word(r, rd.src) != Some("root") || !is_punct(colon, rd.src, ":") {
        return Err(unsupported_at(&ts[1..], rd.src, "supervise").into());
    }
    if word(wd, rd.src) != Some("Watchdog") {
        return Err(unsupported_at(&ts[3..], rd.src, "supervise").into());
    }
    let w = value(wargs, rd.src)?;
    let watchdog = rd.peripheral(&w);
    let mut every = None;
    let mut startup = None;
    let mut user = false;
    for (k, t) in clauses(rd, rest, &["every", "startup"])? {
        match clause_qty(rd, t) {
            Ok(q) if k == "every" => every = Some(q),
            Ok(q) => startup = Some(q),
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    let mut leaves = Vec::new();
    for e in block.entries() {
        let ets = entry_trees(e, rd.src);
        match ets.as_slice() {
            [l, n] if word(l, rd.src) == Some("leaf") && word(n, rd.src).is_some() => {
                leaves.push((Symbol::new(word(n, rd.src).unwrap_or_default()), n.span()));
            }
            _ => return Err(unsupported_at(&ets, rd.src, "supervise entry").into()),
        }
    }
    let watchdog = watchdog?;
    if user {
        return Err(Stop::User);
    }
    let Some(every_s) = every else {
        return Err(FrontDefect::Unsupported("supervise root without every".to_owned()).into());
    };
    Ok(RawRoot {
        watchdog,
        every_s,
        startup_s: startup,
        leaves,
        span,
    })
}

/// Resolve a run's task and argument count; its deadline is written, or the period under
/// `task.deadline: period`, or `Q37209 decision_task_deadline_missing`.
pub(super) fn resolve_run(rd: &mut Rd<'_>, r: RawRun, tasks: &[Task], policy: &Policy) -> R<Run> {
    let Some(t) = tasks.iter().find(|t| t.name == r.task) else {
        return Err(rd.unresolved(r.task.as_str(), r.task_span));
    };
    if t.params.len() != r.args.len() {
        return Err(FrontDefect::Unsupported(format!(
            "run {} with {} arguments for {} parameters",
            r.task,
            r.args.len(),
            t.params.len()
        ))
        .into());
    }
    let deadline_s = match r.deadline_s {
        Some(d) => d,
        None if word_of(policy, "task.deadline") == Some("period") => r.every_s.clone(),
        None => return Err(rd.user("Q37209", r.span, &[("task", r.task.to_string())])),
    };
    Ok(Run {
        task: r.task,
        args: r.args,
        every_s: r.every_s,
        deadline_s,
        budget_s: r.budget_s,
        span: rd.span(r.span),
    })
}

/// Resolve a root's leaves; its startup window is written, or the kick period (21.4).
pub(super) fn resolve_root(
    rd: &mut Rd<'_>,
    r: RawRoot,
    tasks: &[Task],
    failed: &[String],
) -> R<Root> {
    let mut leaves = Vec::new();
    let mut user = false;
    for (l, s) in r.leaves {
        if tasks.iter().any(|t| t.name == l) {
            leaves.push(l);
        } else if failed.iter().any(|f| f == l.as_str()) {
            user = true; // its task's finding is the one reported
        } else {
            rd.unresolved(l.as_str(), s);
            user = true;
        }
    }
    if user {
        return Err(Stop::User);
    }
    let startup_s = r.startup_s.unwrap_or_else(|| r.every_s.clone());
    Ok(Root {
        watchdog: r.watchdog,
        every_s: r.every_s,
        startup_s,
        leaves,
        span: rd.span(r.span),
    })
}
