//! `task`, `run` and `supervise root` (quartzite 20.1, 21.4), slice subset: parameters of the types
//! of [`param_ty`]; the body is read by `body`.

use regolith_diag::Symbol;
use regolith_num::Exact;
use regolith_syntax::{Delim, Span};

use super::body;
use super::policy::word_of;
use super::{Kind, R, Rd, Stop, Tt, Unsup, entry_trees, is_punct, unsupported_at, value, word};
use crate::types::{
    AdcMode, DeclTy, Let, LetValue, Param, ParamTy, Policy, Root, Run, RunArg, Task, UnmodelledSet,
};

/// The task form of this toolchain, for a message.
const TASK: &str = "`task <name>(<param>: <type>, ..) { static ..; <statement>; .. }`";
/// The parameter form, for a message.
const PARAM: &str = "a parameter `<name>: <type>`, a type being `Pin[Output]`, `Pin[Input]`, `Pwm`, `&ResetCause`, \
     `Sensor<Q>`, `Latest<T>`, `shared <T>` or `Saturating<Pwm3>`";
/// The run form, for a message.
const RUN: &str =
    "`run <task>(board.<net> | <let> | &<let>, ..) every <d> [deadline <d>] budget <d>;`";
/// The supervise form, for a message.
const ROOT: &str = "`supervise root: Watchdog(board.<w>) every <d> [startup <d>] [window <p>%] { leaf <task>; .. }`";

/// A `run` line before its task is resolved.
pub(super) struct RawRun {
    task: Symbol,
    task_span: Span,
    args: Vec<(RunArg, Span)>,
    every_s: Option<Exact>,
    deadline_s: Option<Exact>,
    budget_s: Exact,
    /// `<handle>.<event> ->`: the handle, the event and the span of the head.
    event: Option<(Symbol, Symbol, Span)>,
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
    window: Option<Exact>,
    leaves: Vec<(Symbol, Span)>,
    span: Span,
}

/// `task <name>(<p>: Pin[Output], ..) { static ..; <stmt>; .. }`.
pub(super) fn read_task(
    rd: &mut Rd<'_>,
    ts: &[Tt<'_>],
    span: Span,
) -> R<(Task, Vec<UnmodelledSet>)> {
    let [_, name, Tt::Group(Delim::Paren, ps, _), Tt::Block(block)] = ts else {
        return Err(unsupported_at(ts.get(2..).unwrap_or_default(), rd.src, TASK).into());
    };
    let Some(name) = word(name, rd.src) else {
        return Err(unsupported_at(&ts[1..], rd.src, TASK).into());
    };
    let mut params = Vec::new();
    for part in super::tree::split_commas(ps, rd.src) {
        let [n, colon, ty @ ..] = part else {
            return Err(unsupported_at(part.get(1..).unwrap_or_default(), rd.src, PARAM).into());
        };
        let (Some(n), true, false) = (word(n, rd.src), is_punct(colon, rd.src, ":"), ty.is_empty())
        else {
            return Err(unsupported_at(part, rd.src, PARAM).into());
        };
        let ty = param_ty(rd, ty)?;
        let s = Span::new(part[0].span().start, part[part.len() - 1].span().end);
        params.push(Param {
            name: Symbol::new(n),
            ty,
            span: rd.span(s),
        });
    }
    let mut cx = body::Cx::new(&params);
    let touched = rd.shared_touches.len();
    let mut user = false;
    let mut body = Vec::new();
    let mut entries = block.entries().peekable();
    // every `static` first
    while let Some(e) = entries.peek().copied() {
        let ets = entry_trees(e, rd.src);
        if ets.first().and_then(|t| word(t, rd.src)) != Some("static") {
            break;
        }
        entries.next();
        if rd.unterminated(e) {
            user = true;
            continue;
        }
        match body::state(&mut cx, rd, &ets, e.span) {
            Ok(()) => {}
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    match body::stmts(&mut cx, rd, block, entries) {
        Ok(b) => body = b,
        Err(Stop::User) => user = true,
        Err(d) => return Err(d),
    }
    for t in rd.shared_touches.iter_mut().skip(touched) {
        name.clone_into(&mut t.1);
    }
    if user {
        return Err(Stop::User);
    }
    let (states, aggregates, locals) = (cx.states, cx.aggregates, cx.locals);
    let mut sets = cx.sets;
    for s in &mut sets {
        s.owner = Some(Symbol::new(name));
    }
    let task = Task {
        name: Symbol::new(name),
        params,
        states,
        aggregates,
        locals,
        body,
        span: rd.span(span),
    };
    Ok((task, sets))
}

/// A parameter type: `Pin<PA5>[Output]`, `Pin[Output]`, `Pin[Input]`, `Pwm`, `&ResetCause`, `Sensor<Q>`, `Latest<T>`, `shared T` or
/// `Saturating<Pwm3 | Pwm>` (12.1, 12.5, 21.1, 5.1a, 16.2).
fn param_ty(rd: &mut Rd<'_>, ts: &[Tt<'_>]) -> R<ParamTy> {
    let at = ts[0].span();
    match ts {
        [pin, rest @ ..] if word(pin, rd.src) == Some("Pin") && !rest.is_empty() => {
            pin_ty(rd, ts, rest)
        }
        [t, ..] if matches!(word(t, rd.src), Some("Output" | "Input")) => {
            let w = word(t, rd.src).unwrap_or_default().to_owned();
            Err(rd.unresolved(&w, t.span()))
        }
        [t] if word(t, rd.src) == Some("Pwm") => Ok(ParamTy::Pwm),
        [amp, t] if is_punct(amp, rd.src, "&") && word(t, rd.src) == Some("ResetCause") => {
            Ok(ParamTy::ResetCause)
        }
        [k, rest @ ..] if word(k, rd.src) == Some("shared") && !rest.is_empty() => {
            let text = at_text(rd, rest);
            if let Some(stop) = body::misfit_stop(rd, k.span(), &text) {
                return Err(stop);
            }
            match body::ty_of_text(&text) {
                Some(_) => Ok(ParamTy::Shared(Symbol::new(
                    text.chars()
                        .filter(|c| !c.is_whitespace())
                        .collect::<String>(),
                ))),
                None => Err(Unsup::new(
                    "shared",
                    k.span(),
                    format!("the parameter type `shared {text}`; {PARAM} is read"),
                )
                .into()),
            }
        }
        [g, lt, a, gt]
            if is_punct(lt, rd.src, "<")
                && is_punct(gt, rd.src, ">")
                && word(a, rd.src).is_some() =>
        {
            let arg = Symbol::new(word(a, rd.src).unwrap_or_default());
            match word(g, rd.src) {
                Some("Sensor") => Ok(ParamTy::Sensor(arg)),
                Some("Latest") => Ok(ParamTy::Latest(arg)),
                Some("Saturating") if matches!(arg.as_str(), "Pwm3" | "Pwm") => {
                    Ok(ParamTy::Saturating(arg))
                }
                Some(w) => Err(Unsup::new(
                    w,
                    g.span(),
                    format!("the parameter type `{}`; {PARAM} is read", at_text(rd, ts)),
                )
                .into()),
                None => Err(unsupported_at(ts, rd.src, PARAM).into()),
            }
        }
        _ => Err(Unsup::new(
            word(&ts[0], rd.src).unwrap_or("type").to_owned(),
            at,
            format!("the parameter type `{}`; {PARAM} is read", at_text(rd, ts)),
        )
        .into()),
    }
}

/// The pin type after `Pin`: `Pin<PA5>[Output]` or `Pin[Output]`; the direction is the state in the
/// bracket (quartzite 5.1). Only `Output` and `Input` are read; a pin name that is no MCU pin of the board is
/// `R20201 name_unresolved`.
fn pin_ty(rd: &mut Rd<'_>, ts: &[Tt<'_>], rest: &[Tt<'_>]) -> R<ParamTy> {
    let state = match rest {
        [Tt::Group(Delim::Bracket, inner, _)] => inner.as_slice(),
        [lt, n, gt, Tt::Group(Delim::Bracket, inner, _)]
            if is_punct(lt, rd.src, "<")
                && is_punct(gt, rd.src, ">")
                && word(n, rd.src).is_some() =>
        {
            let name = word(n, rd.src).unwrap_or_default().to_owned();
            if name != name.to_ascii_uppercase() {
                return Err(rd.unresolved_pin_case(&name, n.span()));
            }
            if !rd.board.has_mcu_pin(&name) {
                return Err(rd.unresolved(&name, n.span()));
            }
            inner.as_slice()
        }
        _ => {
            return Err(Unsup::new(
                "Pin",
                ts[0].span(),
                format!("the parameter type `{}`; {PARAM} is read", at_text(rd, ts)),
            )
            .into());
        }
    };
    match state {
        [d] if word(d, rd.src) == Some("Output") => Ok(ParamTy::Output),
        [d] if word(d, rd.src) == Some("Input") => Ok(ParamTy::Input),
        _ => Err(Unsup::new(
            "Pin",
            ts[0].span(),
            format!("the parameter type `{}`; {PARAM} is read", at_text(rd, ts)),
        )
        .into()),
    }
}

/// The source text of a run of trees.
fn at_text(rd: &Rd<'_>, ts: &[Tt<'_>]) -> String {
    let (a, z) = (ts[0].span(), ts[ts.len() - 1].span());
    Span::new(a.start, z.end).text(rd.src).to_owned()
}

/// The `<word> <quantity>` clauses after the head of a `run` or `supervise` line.
fn clauses<'t, 'n>(
    rd: &Rd<'_>,
    ts: &'t [Tt<'n>],
    allowed: &[&str],
) -> R<Vec<(String, &'t Tt<'n>)>> {
    let list = allowed
        .iter()
        .map(|a| format!("`{a} <duration>`"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut out: Vec<(String, &Tt<'_>)> = Vec::new();
    let mut i = 0;
    while i < ts.len() {
        let Some(w) = word(&ts[i], rd.src) else {
            return Err(unsupported_at(&ts[i..], rd.src, &format!("the clauses {list}")).into());
        };
        if out.iter().any(|(k, _)| k == w) {
            return Err(Unsup::new(
                w,
                ts[i].span(),
                format!("the clause `{w}` written twice; write it once"),
            )
            .into());
        }
        if !allowed.contains(&w) {
            return Err(Unsup::new(
                w,
                ts[i].span(),
                format!("the clause `{w}`; this toolchain reads the clauses {list}"),
            )
            .into());
        }
        let Some(q) = ts.get(i + 1) else {
            return Err(Unsup::new(
                w,
                ts[i].span(),
                format!("the clause `{w}` without a value; write `{w} <duration>`"),
            )
            .into());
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
    read_run_from(rd, ts, span, None)
}

/// `<handle>.<event> -> run <task>(..) [deadline <d>] budget <d>;` (quartzite 22.2): `ts` is the whole item.
pub(super) fn read_event_run(rd: &mut Rd<'_>, ts: &[Tt<'_>], span: Span) -> R<RawRun> {
    let [h, dot, e, arrow, rest @ ..] = ts else {
        return Err(unsupported_at(ts, rd.src, RUN).into());
    };
    let (Some(h), Some(e)) = (word(h, rd.src), word(e, rd.src)) else {
        return Err(unsupported_at(ts, rd.src, RUN).into());
    };
    if !is_punct(dot, rd.src, ".")
        || !is_punct(arrow, rd.src, "->")
        || rest.first().and_then(|t| word(t, rd.src)) != Some("run")
    {
        return Err(unsupported_at(ts, rd.src, RUN).into());
    }
    let head = Span::new(ts[0].span().start, ts[2].span().end);
    read_run_from(rd, rest, span, Some((Symbol::new(h), Symbol::new(e), head)))
}

fn read_run_from(
    rd: &mut Rd<'_>,
    ts: &[Tt<'_>],
    span: Span,
    event: Option<(Symbol, Symbol, Span)>,
) -> R<RawRun> {
    let [_, t, Tt::Group(Delim::Paren, args, _), rest @ ..] = ts else {
        return Err(unsupported_at(ts.get(2..).unwrap_or_default(), rd.src, RUN).into());
    };
    let Some(task) = word(t, rd.src) else {
        return Err(unsupported_at(&ts[1..], rd.src, RUN).into());
    };
    let mut nets = Vec::new();
    let mut user = false;
    for part in super::tree::split_commas(args, rd.src) {
        // a handle: a `let` by name, or a reference to one, `&name`
        let handle = match part {
            [t] => word(t, rd.src),
            [amp, t] if is_punct(amp, rd.src, "&") => word(t, rd.src),
            _ => None,
        };
        if let Some(h) = handle {
            let s = Span::new(part[0].span().start, part[part.len() - 1].span().end);
            nets.push((RunArg::Handle(Symbol::new(h)), s));
            continue;
        }
        let Some(a) = super::tree::args(part, rd.src)?.pop() else {
            continue;
        };
        if a.name.is_some() {
            return Err(Unsup::new(
                a.name.clone().unwrap_or_default(),
                a.val.span,
                "a named `run` argument; this toolchain reads positional arguments",
            )
            .into());
        }
        match rd.board_name(&a.val) {
            Ok(n) if rd.board.pin(&n).is_some() => nets.push((RunArg::Net(n), a.val.span)),
            Ok(n) if rd.board.refused(&n).is_some() => {
                let found = rd.board.refused(&n).unwrap_or_default().to_vec();
                rd.diags.extend(found);
                user = true;
            }
            Ok(n) if rd.board.unbuilt(&n).is_some() => {
                let why = rd.board.unbuilt(&n).unwrap_or_default();
                let what = format!("{why}, needed by net `{n}`");
                return Err(Unsup::new(n.to_string(), a.val.span, what).into());
            }
            Ok(_) => {
                let text = a.val.span.text(rd.src).to_owned();
                rd.unresolved(&text, a.val.span);
                user = true;
            }
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    let allowed: &[&str] = if event.is_some() {
        &["deadline", "budget"]
    } else {
        &["every", "deadline", "budget"]
    };
    let cl = clauses(rd, rest, allowed)?;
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
    let (Some(budget_s), true) = (budget, every.is_some() || event.is_some()) else {
        return Err(Unsup::item(
            "run",
            "a `run` line without both `every <d>` and `budget <d>`; this toolchain reads \
             periodic runs with a written budget",
        )
        .into());
    };
    Ok(RawRun {
        task: Symbol::new(task),
        task_span: t.span(),
        args: nets,
        every_s: every,
        deadline_s: deadline,
        budget_s,
        event,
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
        return Err(unsupported_at(ts.get(1..).unwrap_or_default(), rd.src, ROOT).into());
    };
    if word(r, rd.src) != Some("root") || !is_punct(colon, rd.src, ":") {
        return Err(unsupported_at(&ts[1..], rd.src, ROOT).into());
    }
    if word(wd, rd.src) != Some("Watchdog") {
        return Err(unsupported_at(&ts[3..], rd.src, ROOT).into());
    }
    let w = value(wargs, rd.src)?;
    let watchdog = rd.peripheral(&w);
    let mut every = None;
    let mut startup = None;
    let mut window = None;
    let mut user = false;
    for (k, t) in clauses(rd, rest, &["every", "startup", "window"])? {
        if k == "window" {
            // `window p%`: a ratio, not a duration (quartzite 21.4)
            let v = value(std::slice::from_ref(t), rd.src)?;
            match rd.qty(&v, Kind::Ratio) {
                Ok(q) => window = Some(q),
                Err(Stop::User) => user = true,
                Err(d) => return Err(d),
            }
            continue;
        }
        match clause_qty(rd, t) {
            Ok(q) if k == "every" => every = Some(q),
            Ok(q) => startup = Some(q),
            Err(Stop::User) => user = true,
            Err(d) => return Err(d),
        }
    }
    if window.is_some()
        && let Ok(w) = &watchdog
        && let Some(at) = rest.iter().find(|t| word(t, rd.src) == Some("window"))
    {
        // the feature word names a register the block must state (16.1b)
        if let Err(Stop::User) = super::pwm::need_window(rd, at.span(), w) {
            user = true;
        }
    }
    let mut leaves = Vec::new();
    for e in block.entries() {
        let ets = entry_trees(e, rd.src);
        match ets.as_slice() {
            [l, n] if word(l, rd.src) == Some("leaf") && word(n, rd.src).is_some() => {
                leaves.push((Symbol::new(word(n, rd.src).unwrap_or_default()), n.span()));
            }
            _ => {
                return Err(unsupported_at(
                    &ets,
                    rd.src,
                    "a root entry `leaf <task>;` (a `within` bound is not read)",
                )
                .into());
            }
        }
    }
    let watchdog = watchdog?;
    if user {
        return Err(Stop::User);
    }
    let Some(every_s) = every else {
        return Err(Unsup::item(
            "supervise",
            "a `supervise root` without `every <d>`; this toolchain reads a root with a written \
             kick period",
        )
        .into());
    };
    Ok(RawRoot {
        watchdog,
        every_s,
        startup_s: startup,
        window,
        leaves,
        span,
    })
}

/// Resolve a run's task and argument count; its deadline is written, or the period under
/// `task.deadline: period`, or `Q37209 decision_task_deadline_missing`.
pub(super) fn resolve_run(
    rd: &mut Rd<'_>,
    r: RawRun,
    tasks: &[Task],
    lets: &[Let],
    shared: &[crate::types::SharedItem],
    policy: &Policy,
) -> R<Run> {
    let Some(t) = tasks.iter().find(|t| t.name == r.task) else {
        return Err(rd.unresolved(r.task.as_str(), r.task_span));
    };
    if t.params.len() != r.args.len() {
        return Err(Unsup::new(
            r.task.as_str(),
            r.task_span,
            format!(
                "`run {}` with {} arguments for {} parameters; this toolchain reads one \
                 argument per parameter",
                r.task,
                r.args.len(),
                t.params.len()
            ),
        )
        .into());
    }
    let mut missing = false;
    for (a, s) in &r.args {
        if let RunArg::Handle(h) = a
            && !lets.iter().any(|l| &l.name == h)
            && !shared.iter().any(|s| &s.name == h)
        {
            rd.unresolved(h.as_str(), *s);
            missing = true;
        }
    }
    if missing {
        return Err(Stop::User);
    }
    object_params(rd, t, &r.args, shared)?;
    let before = rd.diags.len();
    let args: Vec<RunArg> = r.args.iter().map(|(a, _)| a.clone()).collect();
    super::duty::check_commits(rd, t, &args, lets);
    if rd.diags.len() > before {
        return Err(Stop::User);
    }
    let (every_s, event) = match (&r.event, r.every_s.clone()) {
        (Some((h, e, at)), _) => (
            event_period(rd, h, e, *at, lets)?,
            Some((h.clone(), e.clone())),
        ),
        (None, Some(every)) => (every, None),
        (None, None) => return Err(Unsup::item("run", "a `run` line without `every <d>`").into()),
    };
    let deadline_s = match r.deadline_s {
        Some(d) => d,
        None if word_of(policy, "task.deadline") == Some("period") => every_s.clone(),
        None => return Err(rd.user("Q37209", r.span, &[("task", r.task.to_string())])),
    };
    Ok(Run {
        task: r.task,
        args: r.args.into_iter().map(|(a, _)| a).collect(),
        every_s,
        deadline_s,
        budget_s: r.budget_s,
        event,
        span: rd.span(r.span),
    })
}

/// The run line of a task whose body touched a `shared` parameter outside `lock` names the object:
/// each `Q34101` of that task gets a note with the object the argument binds (21.1, N14-L467).
pub(super) fn name_touched_objects(rd: &mut Rd<'_>, r: &RawRun) {
    let touches: Vec<(usize, u32)> = rd
        .shared_touches
        .iter()
        .filter(|t| t.1 == r.task.as_str())
        .map(|t| (t.0, t.2))
        .collect();
    for (at, p) in touches {
        let arg = usize::try_from(p).ok().and_then(|p| r.args.get(p));
        let Some((RunArg::Handle(h), _)) = arg else {
            continue;
        };
        if at >= rd.diags.len() || rd.diags[at].code().to_string() != "Q34101" {
            continue;
        }
        let d = rd.diags.remove(at);
        let note = format!(
            "the parameter is bound to the `shared` object `{h}` by `run {}`",
            r.task
        );
        rd.diags.insert(at, d.note(note));
    }
}

/// The `Latest` and `shared` parameters of `t` bind objects of their type (12.5, 21.1): each
/// mismatch is `R25301 kind_mismatch` at the argument.
fn object_params(
    rd: &mut Rd<'_>,
    t: &Task,
    args: &[(RunArg, Span)],
    shared: &[crate::types::SharedItem],
) -> R<()> {
    let notes: Vec<(Span, String)> = args
        .iter()
        .zip(&t.params)
        .filter_map(|((a, at), p)| Some((*at, object_mismatch(t, p, a, shared)?)))
        .collect();
    for (at, note) in &notes {
        rd.user_note("R25301", *at, note.clone());
    }
    if notes.is_empty() {
        Ok(())
    } else {
        Err(Stop::User)
    }
}

/// The period of an event run (quartzite 22.2): the converter `handle` must be a triggered take whose
/// route is a timer's event, and `event` one of the converter's generators; the period is the timer's
/// take period, `1 / hz`.
fn event_period(
    rd: &mut Rd<'_>,
    handle: &Symbol,
    event: &Symbol,
    at: Span,
    lets: &[Let],
) -> R<Exact> {
    let Some(take) = lets.iter().find_map(|l| match &l.value {
        LetValue::AdcTake(t) if &l.name == handle => Some(t),
        _ => None,
    }) else {
        return Err(rd.unresolved(handle.as_str(), at));
    };
    let block = rd
        .facts
        .peripheral(&take.converter)
        .map(|p| p.block.clone())
        .unwrap_or_default();
    if rd.facts.generator(&block, event).is_none() {
        return Err(rd.user(
            "Q03306",
            at,
            &[
                ("s", format!("{}.{event}", take.converter)),
                (
                    "list",
                    "the events of the converter's `generators` record".to_owned(),
                ),
            ],
        ));
    }
    let AdcMode::Triggered { trigger, .. } = &take.mode else {
        return Err(rd.user_note(
            "Q03301",
            at,
            format!(
                "`{handle}` is a continuous take; an event run needs a triggered converter, whose route gives the period"
            ),
        ));
    };
    let hz = lets.iter().find_map(|l| match &l.value {
        LetValue::PwmTimer(p) if p.timer == trigger.0 => Some(p.hz.clone()),
        _ => None,
    });
    let period = hz.and_then(|hz| Exact::from_int(1).checked_div(&hz).ok());
    period.ok_or_else(|| {
        rd.user_note(
            "Q03301",
            at,
            format!(
                "the trigger `{}.{}` has no timer take to give a period",
                trigger.0, trigger.1
            ),
        )
    })
}

/// Resolve a root's leaves against the contexts, which `run` lines make (21.4, N14-L436); its
/// startup window is written, or the kick period.
pub(super) fn resolve_root(
    rd: &mut Rd<'_>,
    r: RawRoot,
    tasks: &[Task],
    run: &[Symbol],
    failed: &[String],
) -> R<Root> {
    let mut leaves = Vec::new();
    let mut user = false;
    for (l, s) in r.leaves {
        let declared = tasks.iter().any(|t| t.name == l);
        if failed.iter().any(|f| f == l.as_str()) {
            user = true; // its task's finding is the one reported
        } else if declared && run.contains(&l) {
            leaves.push(l);
        } else if declared {
            // a `run` line that did not read has its own finding
            if rd.diags.is_empty() {
                rd.unresolved(l.as_str(), s);
                if let Some(d) = rd.diags.pop() {
                    rd.diags.push(d.note(format!(
                        "task `{l}` has no `run` line, so no context of that name exists to \
                         report alive; add `run {l}(..) every <period> ..;` or remove the leaf"
                    )));
                }
            }
            user = true;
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
        window: r.window,
        leaves,
        span: rd.span(r.span),
    })
}

/// The message when parameter `p` of `t` is bound to an object of another type than its own. A
/// `Latest<T>` binds a `shared` of the layout `T` (or `?T`, which the declared type forms here do
/// not spell; N14-Q291); a `shared T` binds a `shared` declared with the scalar type `T` (21.1;
/// N14-L466), and any other argument is a mismatch too.
fn object_mismatch(
    t: &Task,
    p: &crate::types::Param,
    a: &RunArg,
    shared: &[crate::types::SharedItem],
) -> Option<String> {
    let object = match a {
        RunArg::Handle(h) => shared.iter().find(|s| &s.name == h),
        RunArg::Net(_) => None,
    };
    match &p.ty {
        ParamTy::Latest(want) => match &object?.ty {
            DeclTy::Named { name, .. } if name != want => Some(format!(
                "`{}` is a `{}`, and `{}` of `{}` is a `Latest<{}>`",
                object?.name, name, p.name, t.name, want
            )),
            _ => None,
        },
        ParamTy::Shared(want) => {
            let have = object.and_then(|s| match &s.ty {
                DeclTy::Scalar(ty) => Some(*ty),
                _ => None,
            });
            (have.is_none() || have != body::ty_of_text(want.as_str())).then(|| {
                format!(
                    "`{}` of `{}` is a `shared {want}`, which binds a `shared` object declared \
                     `{want}`",
                    p.name, t.name
                )
            })
        }
        _ => None,
    }
}
