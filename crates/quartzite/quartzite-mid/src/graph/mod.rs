//! Stage 3: the context graph (package WP-M1; quartzite 20.0, 20.4, 29.5.5).
//!
//! Contexts in the unit order of 29.5.5 (decision N14-Q249), derived levels (0 the most urgent), the
//! release table of the tick, the claimed resources in ledger order (Rule T, 20.0; order of N14-Q250), the
//! `runtime:` line of the build report (20.0 rule 4) and the list of checks this build does not run
//! (N14-Q252).
//!
//! Slice subset: a periodic tick, `run` lines, a `budget_timer` monitor, a `watchdog` line whose kick is
//! a step of the tick row, `task_level: pended`. Anything else stage 3 would need is
//! [`MidDefect::Unsupported`] naming it.

use quartzite_front::{
    AdcMode, Board, Checked, FactDb, FieldRef, Handler, Init, Items, LetValue, OutcomeArmKind,
    Panic, PolicyValue, Refusal, RunArg, Runtime, Stmt, TaskLevel,
};
use regolith_diag::{Code, Diagnostic, FixIt, Span, Symbol};

use crate::types::{
    Context, ContextKind, MidDefect, MidFailure, Release, Taken, UNCHECKED_SLICE_2,
};

/// Contexts, levels, claimed resources and the release table of one program.
#[derive(Debug, Clone)]
pub struct Graph {
    contexts: Vec<Context>,
    taken: Vec<Taken>,
    ledger_line: String,
}

/// Build the context graph.
///
/// # Errors
/// [`MidFailure::User`] with `Q34018 context_resource_not_parameter`, the open decisions
/// `Q37202 watchdog_missing`, `Q37203 reset_cause_unread` and `Q37210
/// task_not_watched`, `Q34303 task_watched_twice`, `Q34401 runtime_entry_missing` (one per
/// entry) and the other stage-3 codes; `MidDefect::Unsupported` naming a construct outside
/// the subset.
// frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::blinky_graph_has_its_contexts_levels_and_taken_resources
// frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::a_missing_runtime_entry_is_q34401
#[allow(clippy::too_many_lines)]
pub fn context_graph(c: &Checked, board: &Board, facts: &FactDb) -> Result<Graph, MidFailure> {
    let items = &c.items;
    if facts.arch().task_level != TaskLevel::Pended {
        return Err(unsupported("task_level: tail"));
    }
    resources_not_parameters(items, board.alias().as_str())?;
    errors_dropped(items)?;
    one_owner(items, board)?;
    decisions(items, facts)?;
    rmw_split(items)?;
    let empty = empty_runtime(items);
    let rt = items.runtime.as_ref().unwrap_or(&empty);
    missing_entries(items, rt, facts)?;
    panic_needs_watchdog(items, rt)?;

    // Services entered (20.0): 1 time base, 3 derived levels, 4 monitor, 5 supervision.
    let tick = if items.runs.is_empty() {
        None
    } else {
        rt.tick.as_ref()
    };
    let monitor = if items.runs.is_empty() {
        None
    } else {
        rt.budget_timer.as_ref()
    };

    // Derived levels: one per distinct deadline, the shortest the most urgent (20.1, 21.3).
    let mut keyed: Vec<((u128, u128), String)> = Vec::new();
    for r in &items.runs {
        let d = r.deadline_s.to_canonical();
        if !keyed.iter().any(|(_, k)| *k == d) {
            keyed.push((fraction(&d)?, d));
        }
    }
    keyed.sort_by(|((an, ad), _), ((bn, bd), _)| (an * bd).cmp(&(bn * ad)));
    let task_levels = keyed.len();
    if task_levels > rt.dispatch.len() {
        let span = rt.span.clone();
        return Err(MidFailure::User(vec![
            Diagnostic::new(code("Q34403"))
                .arg("n", task_levels.to_string())
                .arg("pool", rt.dispatch.len().to_string())
                .span(span),
        ]));
    }

    let mut contexts = vec![Context {
        name: Symbol::new("boot"),
        kind: ContextKind::Boot,
        level: None,
        vector: None,
        dispatched_by: None,
        releases: Vec::new(),
    }];
    let mut level = 0u32;
    if let Some(bt) = monitor {
        contexts.push(Context {
            name: Symbol::new("rt.expiry"),
            kind: ContextKind::Expiry,
            level: Some(level),
            vector: Some(peripheral_vector(facts, bt)?),
            dispatched_by: None,
            releases: Vec::new(),
        });
        level += 1;
    }

    // Program contexts: `ctx.<task>`, `.2`, `.3` for a second and third instance (29.5.5).
    let mut names: Vec<Symbol> = Vec::new();
    for r in &items.runs {
        let n = 1 + names
            .iter()
            .filter(|s| base_name(s) == r.task.as_str())
            .count();
        let name = if n == 1 {
            format!("ctx.{}", r.task)
        } else {
            format!("ctx.{}.{n}", r.task)
        };
        names.push(Symbol::new(name));
    }

    if let Some(t) = tick {
        let mut releases = Vec::new();
        for (r, name) in items.runs.iter().zip(&names) {
            // an event run is released by its converter's event, not by the tick (22.2)
            if r.event.is_some() {
                continue;
            }
            releases.push(Release {
                context: name.clone(),
                every_ticks: whole_ticks(
                    r.every_s.checked_mul(&t.hz).ok().map(|x| x.to_canonical()),
                    "run period",
                    &r.span,
                )?,
            });
        }
        if let Some(root) = &items.root {
            whole_ticks(
                root.every_s
                    .checked_mul(&t.hz)
                    .ok()
                    .map(|x| x.to_canonical()),
                "kick period",
                &root.span,
            )?;
        }
        contexts.push(Context {
            name: Symbol::new("rt.tick"),
            kind: ContextKind::Tick,
            level: Some(level),
            vector: Some(peripheral_vector(facts, &t.timer)?),
            dispatched_by: None,
            releases,
        });
        level += 1;
    }
    // One event context per converter event that releases a run (22.2), in source order.
    let mut events: Vec<Context> = Vec::new();
    for (r, name) in items.runs.iter().zip(&names) {
        let Some((handle, event)) = &r.event else {
            continue;
        };
        let converter = items
            .lets
            .iter()
            .find_map(|l| match &l.value {
                LetValue::AdcTake(t) if &l.name == handle => Some(t.converter.clone()),
                _ => None,
            })
            .ok_or_else(|| internal(format!("event run: `{handle}` is no converter take")))?;
        let row = facts
            .peripheral(&converter)
            .ok_or_else(|| internal(format!("peripheral {converter} has no fact row")))?;
        let vector = row
            .vectors
            .iter()
            .find(|(e, _)| e == event)
            .map(|(_, v)| v.clone())
            .ok_or_else(|| unsupported(&format!("{converter} without a vector for `{event}`")))?;
        if facts.vector(&vector).is_none() {
            return Err(internal(format!("vector {vector} has no vectors row")));
        }
        let ename = Symbol::new(format!("rt.{converter}.{event}"));
        let release = Release {
            context: name.clone(),
            every_ticks: 1,
        };
        match events.iter_mut().find(|c| c.name == ename) {
            Some(c) => c.releases.push(release),
            None => events.push(Context {
                name: ename,
                kind: ContextKind::Event,
                level: Some(level),
                vector: Some(vector),
                dispatched_by: None,
                releases: vec![release],
            }),
        }
    }
    for c in &mut events {
        c.level = Some(level);
        level += 1;
    }
    contexts.extend(events);
    for k in 0..task_levels {
        let v = &rt.dispatch[k];
        if facts.vector(v).is_none() {
            return Err(internal(format!("dispatch vector {v} has no vectors row")));
        }
        contexts.push(Context {
            name: Symbol::new(format!("rt.dispatch.{k}")),
            kind: ContextKind::Dispatch,
            level: Some(level),
            vector: Some(v.clone()),
            dispatched_by: None,
            releases: Vec::new(),
        });
        level += 1;
    }
    for (r, name) in items.runs.iter().zip(&names) {
        let d = r.deadline_s.to_canonical();
        let k = keyed.iter().position(|(_, x)| *x == d).unwrap_or(0);
        contexts.push(Context {
            name: name.clone(),
            kind: ContextKind::Task,
            level: None,
            vector: None,
            dispatched_by: Some(Symbol::new(format!("rt.dispatch.{k}"))),
            releases: Vec::new(),
        });
    }
    contexts.push(Context {
        name: Symbol::new("rt.panic"),
        kind: ContextKind::Panic,
        level: None,
        vector: None,
        dispatched_by: None,
        releases: Vec::new(),
    });

    let taken = ledger(
        items,
        rt,
        tick.is_some(),
        monitor.is_some(),
        &names,
        board,
        facts,
    )?;

    let mut services: Vec<String> = Vec::new();
    if tick.is_some() {
        services.push("tick".to_owned());
    }
    if task_levels > 0 {
        let s = if task_levels == 1 { "" } else { "s" };
        services.push(format!("{task_levels} level{s}"));
    }
    if monitor.is_some() {
        services.push("monitor".to_owned());
    }
    if items.root.is_some() {
        services.push("supervision".to_owned());
    }
    let ledger_line = if services.is_empty() {
        "runtime: baseline (no generated context)".to_owned()
    } else {
        format!("runtime: {}", services.join(", "))
    };
    // The report line of each PWM claim follows the `runtime:` line (5.1a rule 1).
    let ledger_line = std::iter::once(ledger_line)
        .chain(crate::pwm::report(items, facts))
        .chain(crate::pwm::commit_report(items))
        .chain(crate::adc::report(items, facts))
        .chain(crate::count::report(items))
        .chain(crate::usart::report(items))
        .chain(crate::i2c::report(items))
        .chain(crate::spi::report(items))
        .chain(identity_report(items, facts))
        .chain(
            // 16.2: no body form reads the cause, so the runtime latches nothing for it.
            items
                .runs
                .iter()
                .flat_map(|r| r.args.iter())
                .any(|a| match a {
                    quartzite_front::RunArg::Handle(h) => items
                        .lets
                        .iter()
                        .any(|l| &l.name == h && l.value == LetValue::ResetCause),
                    quartzite_front::RunArg::Net(_) => false,
                })
                .then(|| "reset cause: not latched (bound, never read)".to_owned()),
        )
        .collect::<Vec<_>>()
        .join("\n");

    // Items the front read and carried unbuilt: a `plant` (a model reference) and a `layout` (a
    // type) put nothing in an image and are reported as carried; the rest (`const`, `shared`, `fn`,
    // a policy row) are what an image needs, so the first, in source order, is the refusal
    // (~4JFPNC2). A `fn` the front typed (its body in the numeric subset) is not among them: it is
    // one unit `fn.<name>` of the image (N14-L452) and the report names it.
    if let Some(r) = items
        .unbuilt
        .iter()
        .find(|r| !CARRIED.contains(&r.form.as_str()))
    {
        return Err(MidFailure::Defect(MidDefect::UnsupportedAt(r.clone())));
    }
    // A `shared` the front evaluated is laid out here (quartzite 21.1 Atomic width): one aligned item
    // and one access when it is no wider than `atomic_width`, else the refusal of N14-Q248.
    let objects = crate::shared::objects(items, facts.arch().atomic_width)
        .map_err(|r| MidFailure::Defect(MidDefect::UnsupportedAt(r)))?;
    let ledger_line = std::iter::once(ledger_line)
        .chain(objects.iter().map(|o| {
            let w = writers(items, &names, &contexts, &o.name);
            o.report(&w.0, w.1)
        }))
        .collect::<Vec<_>>()
        .join("\n");
    let ledger_line = std::iter::once(ledger_line)
        .chain(items.fns.iter().filter_map(|f| {
            f.typed.as_ref().map(|t| {
                format!(
                    "fn {}: built as unit fn.{}, scalar parameters {}, results {}",
                    f.name,
                    f.name,
                    t.ir.params.len(),
                    t.ir.results.len()
                )
            })
        }))
        .collect::<Vec<_>>()
        .join("\n");
    let mut carried: Vec<&str> = items.unbuilt.iter().map(|r| r.form.as_str()).collect();
    carried.sort_unstable();
    carried.dedup();
    let ledger_line = if carried.is_empty() {
        ledger_line
    } else {
        format!(
            "{ledger_line}\ncarried, not lowered: {}",
            carried.join(", ")
        )
    };

    Ok(Graph {
        contexts,
        taken,
        ledger_line,
    })
}

impl Graph {
    /// The contexts in unit order (29.5.5).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::blinky_graph_has_its_contexts_levels_and_taken_resources
    pub fn contexts(&self) -> &[Context] {
        &self.contexts
    }
    /// The claimed resources in ledger order (29.5.5, order of the generated startup).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::blinky_graph_has_its_contexts_levels_and_taken_resources
    pub fn taken(&self) -> &[Taken] {
        &self.taken
    }
    /// The `runtime:` line of the build report (20.0 rule 4).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::blinky_graph_has_its_contexts_levels_and_taken_resources
    pub fn ledger_line(&self) -> String {
        self.ledger_line.clone()
    }
    /// The checks this build did not run (29.5.5, decision N14-Q252).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    // frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::the_unchecked_list_is_exactly_this
    pub fn unchecked(&self) -> &[&'static str] {
        UNCHECKED_SLICE_2
    }
}

fn code(s: &str) -> Code {
    // Every code named here is a row of CODES.md; a typo is a tool defect caught by the tests.
    s.parse()
        .unwrap_or_else(|_| unreachable!("code literal {s}"))
}

fn unsupported(what: &str) -> MidFailure {
    MidFailure::Defect(MidDefect::Unsupported(what.to_owned()))
}

fn internal(what: String) -> MidFailure {
    MidFailure::Defect(MidDefect::Internal(what))
}

fn base_name(s: &Symbol) -> &str {
    let t = s.as_str().strip_prefix("ctx.").unwrap_or(s.as_str());
    t.split('.').next().unwrap_or(t)
}

fn empty_runtime(items: &Items) -> Runtime {
    Runtime::empty(items.policy.span.clone())
}

/// `Q43001 claimed_twice` (19.1): each `run` argument takes its pin, and a pin has one
/// owner, so a second argument naming the same pin is refused.
fn one_owner(items: &Items, board: &Board) -> Result<(), MidFailure> {
    let mut taken: Vec<(&Symbol, String)> = Vec::new();
    let mut ds = Vec::new();
    for r in &items.runs {
        for net in r.args.iter().filter_map(RunArg::net) {
            let pin = board.pin(net).map_or(net, |p| &p.pin);
            let site = format!("{}:{}:{}", r.span.file, r.span.line, r.span.col);
            match taken.iter().find(|t| t.0 == pin) {
                Some((_, first)) => ds.push(
                    Diagnostic::new(code("Q43001"))
                        .arg("r", format!("`{}.{net}`", board.alias()))
                        .arg("site", first.clone())
                        .span(r.span.clone()),
                ),
                None => taken.push((pin, site)),
            }
        }
    }
    if ds.is_empty() {
        Ok(())
    } else {
        Err(MidFailure::User(ds))
    }
}

/// `Q34018 context_resource_not_parameter`, one per statement of a task body that names a board
/// resource directly (20.1 rule 11; N14-L416), in source order.
///
/// The resource is named by its whole path (`board.led`), and when a `run` line already passes it
/// to a parameter of the task the fix-it names that parameter (finding E11/W6 of ~04Y1TJR).
fn resources_not_parameters(items: &Items, alias: &str) -> Result<(), MidFailure> {
    let ds: Vec<Diagnostic> = items
        .tasks
        .iter()
        .flat_map(|t| {
            t.body.iter().filter_map(move |s| match s {
                Stmt::BoardPath { path, span } => {
                    let whole = format!("{alias}.{path}");
                    let param = items
                        .runs
                        .iter()
                        .filter(|r| r.task == t.name)
                        .find_map(|r| r.args.iter().position(|a| a.net() == Some(path)))
                        .and_then(|k| t.params.get(k));
                    let fix = match param {
                        Some(p) => format!(
                            "write `{}` in place of `{whole}`: the run line passes `{whole}` to the parameter `{}` of `{}`",
                            p.name, p.name, t.name
                        ),
                        None => format!(
                            "add a parameter to `{}` and pass `{whole}` to it on its run line; write the parameter in place of `{whole}`",
                            t.name
                        ),
                    };
                    Some(
                        Diagnostic::new(code("Q34018"))
                            .arg("c", t.name.as_str())
                            .arg("r", format!("`{whole}`"))
                            .fixit(FixIt {
                                text: fix,
                                replace: None,
                            })
                            .span(span.clone()),
                    )
                }
                _ => None,
            })
        })
        .collect();
    if ds.is_empty() {
        Ok(())
    } else {
        Err(MidFailure::User(ds))
    }
}

/// `Q34123 error_dropped`, one per handler or arm of a task body that takes an error and
/// does nothing (23.1; decisions N14-Q176, N14-M267), in source order.
///
/// Every task with a `run` line is released by a period or an event, so its body is a periodic or
/// interrupt context. The findings are `catch {}` over a call of a `fn` that returns `T!E` or
/// `?T!E` (at the `catch` word), and an arm `error(e) => {}`, `error.Name => {}` or, when the
/// matched `fn` can fail, `_ => {}` (at the arm). A `catch return`, an arm that does anything and
/// `none => {}` are accepted.
fn errors_dropped(items: &Items) -> Result<(), MidFailure> {
    let mut ds = Vec::new();
    for t in items
        .tasks
        .iter()
        .filter(|t| items.runs.iter().any(|r| r.task == t.name))
    {
        dropped_in(items, &t.body, &mut ds);
    }
    if ds.is_empty() {
        Ok(())
    } else {
        Err(MidFailure::User(ds))
    }
}

/// Whether the program `fn` `name` returns an outcome with an error set.
fn can_fail(items: &Items, name: &Symbol) -> bool {
    items.fns.iter().find(|f| &f.name == name).is_some_and(|f| {
        matches!(
            f.ret_syntax.as_ref().map(|r| &r.kind),
            Some(quartzite_front::outcome::TypeKind::Outcome { .. })
        )
    })
}

fn dropped_in(items: &Items, body: &[Stmt], ds: &mut Vec<Diagnostic>) {
    let finding = |at: &Span, what: String, fix: &str| {
        Diagnostic::new(code("Q34123"))
            .span(at.clone())
            .note(what)
            .fixit(FixIt {
                text: fix.to_owned(),
                replace: None,
            })
    };
    for s in body {
        match s {
            Stmt::Call {
                callee,
                handler: Handler::Empty(at),
                ..
            } if can_fail(items, callee) => ds.push(finding(
                at,
                format!("`catch {{}}` takes the error of `{callee}` and does nothing"),
                "write `catch return` to end the release on an error",
            )),
            Stmt::Match { callee, arms, .. } => {
                for a in arms.iter().filter(|a| a.empty) {
                    let drops = match &a.kind {
                        OutcomeArmKind::ErrorAny | OutcomeArmKind::ErrorMember(_) => true,
                        OutcomeArmKind::Wild => can_fail(items, callee),
                        OutcomeArmKind::Ok | OutcomeArmKind::None => false,
                    };
                    if drops {
                        ds.push(finding(
                            &a.at,
                            format!(
                                "the arm `{}` takes the error of `{callee}` and does nothing",
                                a.text
                            ),
                            "write `return` in the arm to end the release on an error",
                        ));
                    }
                }
            }
            Stmt::If { then, els, .. } | Stmt::Branch { then, els, .. } => {
                dropped_in(items, then, ds);
                dropped_in(items, els, ds);
            }
            Stmt::Lock { body, .. } => dropped_in(items, body, ds),
            _ => {}
        }
    }
}

/// The report line of the startup identity (quartzite 16.2, decision N14-L465): under `check` a
/// part whose `revision_id` is `unreadable(..)` checks the board identity only, and the report
/// says so. A readable revision id is checked and prints nothing.
fn identity_report(items: &Items, facts: &FactDb) -> Option<String> {
    (policy_word(items, "startup.identity") == Some("check")
        && matches!(
            facts.revision_id(),
            Some(quartzite_front::RevisionId::Unreadable(_))
        ))
    .then(|| "identity: board only (revision id unreadable)".to_owned())
}

/// The word the policy holds for `key`; `None` when the entry is unset.
fn policy_word<'i>(items: &'i Items, key: &str) -> Option<&'i str> {
    items
        .policy
        .entries
        .iter()
        .find(|e| e.key.as_str() == key)
        .and_then(|e| match &e.value {
            PolicyValue::Word(w) | PolicyValue::Waived { word: w, .. } => Some(w.as_str()),
            PolicyValue::Int(_) => None,
        })
}

/// The open decisions of stage 3 (quartzite 16.2, 21.4, 27.5): under `startup.reset_cause:
/// must_read` (or unset) a program with no top-level `let <x> = board.reset_cause;` is `Q37203
/// reset_cause_unread`; under `supervision.watchdog: required` (or unset) a program with
/// an `every` task and no `watchdog` line is `Q37202 watchdog_missing`, with a line each
/// task that no `watch` names is `Q37210 task_not_watched`, and a task named twice is
/// `Q34303 task_watched_twice`. A relaxed entry is a counted waiver checked at stage 1.
fn decisions(items: &Items, facts: &FactDb) -> Result<(), MidFailure> {
    let mut ds = Vec::new();
    let must_read = policy_word(items, "startup.reset_cause").is_none_or(|w| w == "must_read");
    if must_read && !items.lets.iter().any(|l| l.value == LetValue::ResetCause) {
        ds.push(
            Diagnostic::new(code("Q37203"))
                .span(items.policy.span.clone())
                .note(
                    "the reset cause is never read; write `let cause = board.reset_cause;` at top \
                     level (quartzite 16.2)",
                ),
        );
    }
    let required = policy_word(items, "supervision.watchdog").is_none_or(|w| w == "required");
    if required {
        match &items.root {
            None => {
                if let Some(r) = items.runs.first() {
                    let watchdog = watchdog_of(facts);
                    ds.push(
                        Diagnostic::new(code("Q37202"))
                            .arg("task", r.task.as_str())
                            .arg("watchdog", watchdog.clone())
                            .arg("tick or task", "the tick")
                            .arg(
                                "listed alternatives",
                                "`supervision.watchdog: optional assumed(because: \"..\", \
                                 expires: \"<yyyy-mm-dd>\")`",
                            )
                            .span(r.span.clone())
                            .note(format!(
                                "`{}` runs `every` and nothing watches it; write `watchdog \
                                 {watchdog} every <d> {{ watch {}; }}` (quartzite 21.4)",
                                r.task, r.task
                            )),
                    );
                }
            }
            Some(root) => {
                let mut seen: Vec<&str> = Vec::new();
                for l in &root.leaves {
                    if seen.contains(&l.as_str()) {
                        ds.push(
                            Diagnostic::new(code("Q34303"))
                                .span(root.span.clone())
                                .note(format!("`watch {l};` is written twice; write it once")),
                        );
                    }
                    seen.push(l.as_str());
                }
                let mut named: Vec<&str> = Vec::new();
                for r in &items.runs {
                    if named.contains(&r.task.as_str()) {
                        continue;
                    }
                    named.push(r.task.as_str());
                    if !root.leaves.iter().any(|l| l == &r.task) {
                        ds.push(
                            Diagnostic::new(code("Q37210"))
                                .arg("c", r.task.as_str())
                                .span(r.span.clone())
                                .note(format!(
                                    "`{}` runs `every` and no `watch` names it; add \
                                     `watch {};` to the `watchdog` line (quartzite 21.4)",
                                    r.task, r.task
                                )),
                        );
                    }
                }
            }
        }
    }
    if ds.is_empty() {
        Ok(())
    } else {
        Err(MidFailure::User(ds))
    }
}

/// The watchdog a `watchdog` line names on this part, as the program writes it: the first
/// peripheral of the part named as a watchdog, or a description when the part states none.
fn watchdog_of(facts: &FactDb) -> String {
    ["iwdg", "wdt", "wdog", "wwdg"]
        .iter()
        .find(|n| facts.peripheral(&Symbol::new(**n)).is_some())
        .map_or_else(
            || "a watchdog peripheral of the part".to_owned(),
            |n| format!("board.{n}"),
        )
}

/// The candidates of the part's `runtime_default` for one entry (16.1b), by name as 20.0 rule 2
/// prints them (`candidates tim14, tim16`); `None` when the part states no default for it.
fn default_candidates(facts: &FactDb, entry: &str) -> Option<String> {
    let d = facts.runtime_default()?;
    let list = |xs: &[Symbol]| xs.iter().map(Symbol::as_str).collect::<Vec<_>>().join(", ");
    match entry {
        "tick" => d.tick.as_ref().map(|t| t.timer.to_string()),
        "dispatch" => (!d.dispatch.is_empty()).then(|| list(&d.dispatch)),
        "budget_timer" => d.budget_timer.as_ref().map(Symbol::to_string),
        _ => None,
    }
}

/// The generated panic path resets by the watchdog it stops kicking (29.5.5: the part states no
/// reset sequence), so with no `watchdog` line it waits forever. Where the monitor can route an
/// overrun to it (a `budget_timer:` and a `run` line), the program is a plain refusal (N14-L429)
/// naming the `panic:` entry and the line to write, from `check` and `build` alike.
fn panic_needs_watchdog(items: &Items, rt: &Runtime) -> Result<(), MidFailure> {
    if items.root.is_some() || rt.budget_timer.is_none() || items.runs.is_empty() {
        return Ok(());
    }
    let word = match rt.panic {
        Some(Panic::ResetSystem) => "reset_system",
        _ => "reset_after(blackbox)",
    };
    Err(MidFailure::Defect(MidDefect::UnsupportedAt(Refusal {
        form: "panic".to_owned(),
        span: rt.span.clone(),
        what: format!(
            "`panic: {word}` with no `watchdog` line: this toolchain resets only by the \
             watchdog, so the panic path an overrun of `budget_timer:` enters would wait forever; \
             write `watchdog board.<w> every <d> {{ watch <task>; }}`"
        ),
    })))
}

/// `Q34401 runtime_entry_missing`, one per entry, in the key order of 20.4 (20.0 rule 2); `cache:`
/// is required on a part with a cache and is `Q34402 runtime_entry_unused` on a part without one
/// (20.4, N14-Q259).
#[allow(clippy::too_many_lines)] // one entry after another, in the key order of 20.4
fn missing_entries(items: &Items, rt: &Runtime, facts: &FactDb) -> Result<(), MidFailure> {
    let mut ds = Vec::new();
    if let Some(r) = items.runs.first() {
        let construct = format!("every {}s", r.every_s.to_canonical());
        let mk = |entry: &str, n: &str, service: &str, what: &str| {
            Diagnostic::new(code("Q34401"))
                .arg("construct", construct.clone())
                .arg("context", r.task.as_str())
                .arg("entry", entry)
                .arg("n", n)
                .arg("name", service)
                .arg("what it takes", what)
                .arg(
                    "resources",
                    default_candidates(facts, entry)
                        .unwrap_or_else(|| format!("the part states none for `{entry}:`")),
                )
                .arg(
                    "listed alternatives",
                    "delete the `run` lines: a program with no `every` task needs no time base",
                )
                .span(r.span.clone())
        };
        if rt.tick.is_none() {
            ds.push(mk("tick", "1", "time base", "one timer and its vector"));
        }
        if rt.dispatch.is_empty() {
            ds.push(mk(
                "dispatch",
                "3",
                "derived levels",
                "one pool vector per level",
            ));
        }
        if rt.budget_timer.is_none() {
            ds.push(mk(
                "budget_timer",
                "4",
                "execution-time monitor",
                "one timer and its vector",
            ));
        }
    }
    if let Some(r) = items.runs.first() {
        // The state of an `every` task lives in task frames and in zeroed runtime state (the
        // tick phase, the alive flags): `frames:` and `init: [zero(.bss)]` (20.4; N14-Q265).
        let image = |entry: &str, what: &str| {
            Diagnostic::new(code("Q34401"))
                .arg("construct", format!("every {}s", r.every_s.to_canonical()))
                .arg("context", r.task.as_str())
                .arg("entry", entry)
                .arg("n", "S2")
                .arg("name", "CRT0, a startup step and not a service")
                .arg("what it takes", what)
                .arg("resources", "the RAM regions of the part facet")
                .arg(
                    "listed alternatives",
                    "delete the run lines: a program with no every task keeps no task state",
                )
                .span(r.span.clone())
        };
        if items.runtime.is_some() && rt.frames.is_none() {
            ds.push(image(
                "frames",
                "frames: board.<region>.static, one RAM region for task frames",
            ));
        }
        let zero = rt
            .init
            .iter()
            .any(|i| matches!(i, Init::Zero { kind } if kind.as_str() == "bss"));
        if items.runtime.is_some() && !zero {
            ds.push(image(
                "init",
                "init: [zero(.bss), copy(.data, from: flash)], zeroed runtime state for each task",
            ));
        }
    }
    if items.runtime.is_some() {
        // Every image has a reset entry, a stack, a vector table and an idle loop (20.0 S0, S1,
        // S5; N14-Q265), so these entries are needed by any program that writes `runtime`.
        let boot = |entry: &str, n: &str, step: &str, what: &str| {
            Diagnostic::new(code("Q34401"))
                .arg("construct", "the image")
                .arg("context", "boot")
                .arg("entry", entry)
                .arg("n", n)
                .arg("name", format!("{step}, a startup step and not a service"))
                .arg("what it takes", what)
                .arg("resources", "the regions and slots of the part facet")
                .arg(
                    "listed alternatives",
                    "none: every image has a reset entry, a stack, a vector table and an idle loop",
                )
                .span(rt.span.clone())
        };
        if rt.stack.is_none() {
            ds.push(boot(
                "stack",
                "S1",
                "ENTRY",
                "stack: board.<region>[<lo>..<hi>], one RAM range",
            ));
        }
        if rt.vectors.is_none() {
            ds.push(boot(
                "vectors",
                "S0",
                "RESET",
                "vectors: board.image.<slot>, the image slot of the vector table",
            ));
        }
        if rt.idle.is_none() {
            ds.push(boot(
                "idle",
                "S5",
                "RUN",
                "idle: wfi, idle: loop or idle: sleep(<mode>), what the core does when no context is ready",
            ));
        }
        // `fpu` is required on every core with an FPU whatever the program computes (20.4): it
        // names startup's coprocessor-access setup. The part states that its core has one by an
        // `fpu:` in its `runtime_default`; the architecture profile carries no FPU row.
        let has_fpu = facts.runtime_default().is_some_and(|d| d.fpu.is_some());
        if rt.fpu.is_none() && has_fpu {
            ds.push(
                Diagnostic::new(code("Q34401"))
                    .arg("construct", "the FPU of the core")
                    .arg("context", "boot")
                    .arg("entry", "fpu")
                    .arg("n", "S2")
                    .arg("name", "CRT0, a startup step and not a service")
                    .arg(
                        "what it takes",
                        "the coprocessor access and lazy stacking of the core's FPU",
                    )
                    .arg("resources", "`save_in_isr(false)`, `save_in_isr(true)`")
                    .arg(
                        "listed alternatives",
                        "none: the setup exists whatever the program computes",
                    )
                    .span(rt.span.clone()),
            );
        }
        match (&rt.cache, facts.caches().is_empty()) {
            (None, false) => {
                let caches = facts
                    .caches()
                    .iter()
                    .map(|c| c.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                ds.push(
                    Diagnostic::new(code("Q34401"))
                        .arg("construct", "the caches of the part")
                        .arg("context", "boot")
                        .arg("entry", "cache")
                        .arg("n", "S2")
                        .arg("name", "CRT0, a startup step and not a service")
                        .arg("what it takes", "the caches the image runs with, on or off")
                        .arg("resources", caches)
                        .arg(
                            "listed alternatives",
                            "`cache: none` to run with every cache off",
                        )
                        .span(rt.span.clone()),
                );
            }
            (Some(_), true) => ds.push(
                Diagnostic::new(code("Q34402"))
                    .arg("k", "cache")
                    .span(rt.span.clone()),
            ),
            _ => {}
        }
    }
    if ds.is_empty() {
        Ok(())
    } else {
        Err(MidFailure::User(ds))
    }
}

/// A non-negative decimal canonical spelling (CANON K8) as `(num, den)`; `None` for `p/q` or a pi power.
fn parse_decimal(s: &str) -> Option<(u128, u128)> {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    if int.is_empty()
        || !int.bytes().all(|b| b.is_ascii_digit())
        || !frac.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let den = 10u128.checked_pow(u32::try_from(frac.len()).ok()?)?;
    let num = format!("{int}{frac}").parse::<u128>().ok()?;
    Some((num, den))
}

/// The unbuilt item forms that put nothing in an image: carried and reported, not refused.
const CARRIED: [&str; 2] = ["layout", "plant"];

/// The deadline as a fraction, for ordering levels.
fn fraction(canonical: &str) -> Result<(u128, u128), MidFailure> {
    parse_decimal(canonical)
        .ok_or_else(|| unsupported(&format!("deadline {canonical}s is not a decimal")))
}

/// `period * hz` as a whole positive number of tick entries; otherwise `UnsupportedAt` the line
/// that writes the period (N14-L428) until `time.tick_tolerance` is read (29.5.5, 13.1).
fn whole_ticks(
    canonical_product: Option<String>,
    what: &str,
    at: &Span,
) -> Result<u64, MidFailure> {
    let Some(p) = canonical_product else {
        return Err(internal(format!("{what}: product out of range")));
    };
    match parse_decimal(&p) {
        Some((n, 1)) if n > 0 => {
            u64::try_from(n).map_err(|_| internal(format!("{what}: {n} ticks")))
        }
        _ => Err(MidFailure::Defect(MidDefect::UnsupportedAt(Refusal {
            form: "every".to_owned(),
            span: at.clone(),
            what: format!(
                "a {what} that is not a whole number of tick periods ({p} ticks); this \
                 toolchain builds a period that is a whole multiple of the tick period"
            ),
        }))),
    }
}

/// The vector source a peripheral row states (`vector:`).
fn peripheral_vector(facts: &FactDb, p: &Symbol) -> Result<Symbol, MidFailure> {
    let row = facts
        .peripheral(p)
        .ok_or_else(|| internal(format!("peripheral {p} has no fact row")))?;
    let v = row
        .vector
        .clone()
        .ok_or_else(|| unsupported(&format!("{p} without a vector")))?;
    if facts.vector(&v).is_none() {
        return Err(internal(format!("vector {v} has no vectors row")));
    }
    Ok(v)
}

fn extent(facts: &FactDb, p: &Symbol) -> Result<(u64, u64), MidFailure> {
    facts
        .peripheral(p)
        .map(|r| r.extent)
        .ok_or_else(|| internal(format!("peripheral {p} has no fact row")))
}

/// The runtime ledger (Rule T, 20.0) in ledger order (29.5.5, N14-Q250): the `runtime` entries in the
/// key order of 20.4, the program's claims in source order, the watchdog; then each register block the
/// generated code writes for those rows (gates, level, enable and pend fields, the vector base, the
/// reset cause, the clock floor item's blocks), once, with the demander that first needs it, so that
/// no generated access lies outside the ledger (`Q84420 runtime_ledger_escape`, not run: `ledger_escape`).
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn ledger(
    items: &Items,
    rt: &Runtime,
    tick: bool,
    monitor: bool,
    names: &[Symbol],
    board: &Board,
    facts: &FactDb,
) -> Result<Vec<Taken>, MidFailure> {
    let mut rows: Vec<Taken> = Vec::new();
    let row = |r: &Symbol, d: &str, e: Option<(u64, u64)>| Taken {
        resource: r.clone(),
        demander: Symbol::new(d),
        extent: e,
    };
    if let (true, Some(t)) = (tick, rt.tick.as_ref()) {
        rows.push(row(&t.timer, "tick", Some(extent(facts, &t.timer)?)));
        rows.push(row(&peripheral_vector(facts, &t.timer)?, "tick", None));
    }
    if !items.runs.is_empty() {
        // every pool member is taken, used or not (20.4)
        for v in &rt.dispatch {
            rows.push(row(v, "dispatch", None));
        }
    }
    if let (true, Some(bt)) = (monitor, rt.budget_timer.as_ref()) {
        rows.push(row(bt, "budget_timer", Some(extent(facts, bt)?)));
        rows.push(row(&peripheral_vector(facts, bt)?, "budget_timer", None));
    }
    for c in rt.cache.iter().flatten() {
        let f = facts
            .cache(c)
            .ok_or_else(|| internal(format!("cache {c} has no caches entry")))?;
        rows.push(row(c, "cache", Some(extent(facts, &f.on.peripheral)?)));
    }
    // A PWM claim holds its timer, and each port of a channel's pins once (5.1a).
    for l in &items.lets {
        let held: Vec<&Symbol> = match &l.value {
            LetValue::PwmTimer(t) => vec![&t.timer],
            // A converter claim holds the converter and, below, the vectors of its events.
            LetValue::AdcTake(t) => vec![&t.converter],
            // A counted timer holds the ports of its two input pins.
            LetValue::Count(c) => std::iter::once(&c.timer)
                .chain(c.pins.iter().map(|p| &p.port))
                .collect(),
            // A serial port holds its peripheral and the ports of its pins.
            LetValue::Usart(u) => std::iter::once(&u.peripheral)
                .chain([&u.tx, &u.rx].into_iter().flatten().map(|p| &p.port))
                .collect(),
            // A spi claim holds its peripheral: its row brings the clock gate in S4.
            LetValue::Spi(s) => vec![&s.peripheral],
            // An I2C claim holds its peripheral: `start_i2c` runs in S4.
            LetValue::I2c(t) => vec![&t.peripheral],
            LetValue::PwmChannel(c) => std::iter::once(&c.out)
                .chain(&c.out_n)
                .map(|p| &p.port)
                .collect(),
            _ => Vec::new(),
        };
        for r in held {
            if rows.iter().any(|t| &t.resource == r) {
                continue;
            }
            rows.push(row(r, l.name.as_str(), Some(extent(facts, r)?)));
        }
        // A continuous claim takes no vector: it raises no event (D10).
        if let LetValue::AdcTake(t) = &l.value
            && matches!(t.mode, AdcMode::Triggered { .. })
        {
            let p = facts
                .peripheral(&t.converter)
                .ok_or_else(|| internal(format!("peripheral {} has no fact row", t.converter)))?;
            for v in p.vectors.iter().map(|(_, v)| v).chain(&p.vector) {
                if !rows.iter().any(|r| &r.resource == v) {
                    rows.push(row(v, l.name.as_str(), None));
                }
            }
        }
    }
    for (r, name) in items.runs.iter().zip(names) {
        for a in r.args.iter().filter_map(RunArg::net) {
            let pin = board
                .pin(a)
                .ok_or_else(|| internal(format!("board.{a} has no MCU pin")))?;
            // the claim is the port's register block, once for all its pins
            if rows.iter().any(|t| t.resource == pin.port) {
                continue;
            }
            rows.push(row(
                &pin.port,
                name.as_str(),
                Some(extent(facts, &pin.port)?),
            ));
        }
    }
    if let Some(root) = &items.root {
        rows.push(row(
            &root.watchdog,
            "watchdog",
            Some(extent(facts, &root.watchdog)?),
        ));
    }

    // The blocks the generated code writes for the rows above.
    let mut blocks: Vec<(Symbol, Symbol)> = Vec::new();
    let mut need = |p: &Symbol, d: &Symbol| {
        if !blocks.iter().any(|(b, _)| b == p) {
            blocks.push((p.clone(), d.clone()));
        }
    };
    let field = |f: &Option<FieldRef>| f.as_ref().map(|f| f.peripheral.clone());
    for t in &rows {
        if t.extent.is_some() {
            if let Some(g) = facts.peripheral(&t.resource).and_then(|p| field(&p.gate)) {
                need(&g, &t.demander);
            }
        } else if let Some(v) = facts.vector(&t.resource) {
            for p in [
                field(&v.level),
                field(&v.enable),
                v.pend.as_ref().map(|s| s.peripheral.clone()),
            ]
            .into_iter()
            .flatten()
            {
                need(&p, &t.demander);
            }
        }
    }
    if rt.vectors.is_some()
        && let Some(p) = field(&facts.arch().vector_base)
    {
        need(&p, &Symbol::new("vectors"));
    }
    if items.lets.iter().any(|l| l.value == LetValue::ResetCause)
        && let Some(rc) = facts.reset_cause()
    {
        need(&rc.read.peripheral, &Symbol::new("boot"));
    }
    // The clock floor item (20.0; N14-Q258): each block a sequence of the solved clock's `apply`
    // list writes, and the block of its gate. An unsolved clock is reported by `lower`.
    if let Ok(Some(hz)) = board.sysclk_hz()
        && let Ok(plan) = facts.clock_plan(&hz)
    {
        let clock = Symbol::new("clock");
        for a in &plan.apply {
            if let Some(g) = facts.peripheral(&a.peripheral).and_then(|p| field(&p.gate)) {
                need(&g, &clock);
            }
            need(&a.peripheral, &clock);
        }
    }
    for (b, d) in blocks {
        if rows.iter().any(|t| t.resource == b) {
            continue;
        }
        let e = extent(facts, &b)?;
        rows.push(Taken {
            resource: b,
            demander: d,
            extent: Some(e),
        });
    }
    Ok(rows)
}

/// `Q34134 shared_rmw_split` (21.1, N14-Q174): a task writes, whatever it writes, a `shared` object
/// it also read earlier in the same release, outside one `lock` of it, while another run writes the same object. Each of
/// `x.read()` and `x.write(e)` is its own lock, so an update can be lost between them.
fn rmw_split(items: &Items) -> Result<(), MidFailure> {
    let mut ds = Vec::new();
    let mut seen: Vec<Span> = Vec::new();
    for (ri, r) in items.runs.iter().enumerate() {
        let Some(task) = items.tasks.iter().find(|t| t.name == r.task) else {
            continue;
        };
        for (i, a) in r.args.iter().enumerate() {
            let quartzite_front::RunArg::Handle(object) = a else {
                continue;
            };
            if !task
                .params
                .get(i)
                .is_some_and(|p| matches!(p.ty, quartzite_front::ParamTy::Shared(_)))
            {
                continue;
            }
            let others = items.runs.iter().enumerate().any(|(rj, o)| {
                rj != ri
                    && o.args.iter().enumerate().any(|(j, b)| {
                        matches!(b, quartzite_front::RunArg::Handle(h) if h == object)
                            && items
                                .tasks
                                .iter()
                                .find(|t| t.name == o.task)
                                .is_some_and(|t| {
                                    t.params.get(j).is_some_and(|p| {
                                        matches!(p.ty, quartzite_front::ParamTy::Shared(_))
                                    }) && writes(&t.body, j)
                                })
                    })
            });
            if !others {
                continue;
            }
            let Ok(param) = u32::try_from(i) else {
                continue;
            };
            if let Some(span) = split_write(&task.body, param, false, &mut false)
                && !seen.contains(&span)
            {
                ds.push(
                    Diagnostic::new(code("Q34134"))
                        .span(span.clone())
                        .note(format!(
                            "`{object}` is read and then written outside one `lock`; write `lock {} {{ .. }}` around the update",
                            task.params[i].name
                        )),
                );
                seen.push(span);
            }
        }
    }
    if ds.is_empty() {
        Ok(())
    } else {
        Err(MidFailure::User(ds))
    }
}

/// The span of the first `<p>.write(e)` of parameter `param`, outside a `lock` of it, that comes
/// after a read of `param` in the same release, whatever `e` is (21.1). `read` is whether a read
/// of `param` has come on the path so far; a read inside a `lock` counts, for the lock ends.
fn split_write(
    body: &[quartzite_front::Stmt],
    param: u32,
    locked: bool,
    read: &mut bool,
) -> Option<Span> {
    use quartzite_front::Stmt;
    let none: [u32; 0] = [];
    let hit = |e: &quartzite_front::Expr, read: &mut bool| {
        if reads(e, param, &none) {
            *read = true;
        }
    };
    for s in body {
        match s {
            Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::PinSet { value, .. } => {
                hit(value, read);
            }
            Stmt::SharedWrite {
                param: p,
                value,
                span,
            } if *p == param => {
                hit(value, read);
                if !locked && *read {
                    return Some(span.clone());
                }
            }
            Stmt::Lock { param: p, body, .. } => {
                if let Some(h) = split_write(body, param, locked || *p == param, read) {
                    return Some(h);
                }
            }
            Stmt::If {
                cond, then, els, ..
            } => {
                hit(cond, read);
                let mut r_then = *read;
                let mut r_els = *read;
                if let Some(h) = split_write(then, param, locked, &mut r_then)
                    .or_else(|| split_write(els, param, locked, &mut r_els))
                {
                    return Some(h);
                }
                *read = r_then || r_els;
            }
            Stmt::Branch { then, els, .. } => {
                let mut r_then = *read;
                let mut r_els = *read;
                if let Some(h) = split_write(then, param, locked, &mut r_then)
                    .or_else(|| split_write(els, param, locked, &mut r_els))
                {
                    return Some(h);
                }
                *read = r_then || r_els;
            }
            _ => {}
        }
    }
    None
}

/// Whether `e` reads `param` or a local in `tainted`.
fn reads(e: &quartzite_front::Expr, param: u32, tainted: &[u32]) -> bool {
    use quartzite_front::Expr;
    match e {
        Expr::Shared { param: p, .. } => *p == param,
        Expr::Local(l) => tainted.contains(l),
        Expr::Not(x) | Expr::Neg(x) | Expr::Kernel(_, x) => reads(x, param, tainted),
        Expr::Conv { value, .. } => reads(value, param, tainted),
        Expr::Bin(_, a, b)
        | Expr::Cmp(_, a, b)
        | Expr::CmpU(_, a, b)
        | Expr::Rem(a, b)
        | Expr::And(a, b)
        | Expr::Or(a, b) => reads(a, param, tainted) || reads(b, param, tainted),
        Expr::Div { num, den, .. } => reads(num, param, tainted) || reads(den, param, tainted),
        _ => false,
    }
}

/// Whether `body` holds a `<shared>.write(..)` of parameter `param`, in an arm too.
fn writes(body: &[quartzite_front::Stmt], param: usize) -> bool {
    use quartzite_front::Stmt;
    body.iter().any(|s| match s {
        Stmt::SharedWrite { param: p, .. } => usize::try_from(*p) == Ok(param),
        Stmt::Lock { body, .. } => writes(body, param),
        Stmt::If { then, els, .. } | Stmt::Branch { then, els, .. } => {
            writes(then, param) || writes(els, param)
        }
        _ => false,
    })
}

/// The task contexts that write the `shared` object `object` through a `shared T` parameter, and
/// the ceiling: the most urgent level of the dispatch contexts that run them (21.1, N14-L466).
fn writers(
    items: &Items,
    names: &[Symbol],
    contexts: &[Context],
    object: &Symbol,
) -> (Vec<Symbol>, Option<u32>) {
    let mut out = Vec::new();
    let mut ceiling: Option<u32> = None;
    for (r, name) in items.runs.iter().zip(names) {
        let Some(task) = items.tasks.iter().find(|t| t.name == r.task) else {
            continue;
        };
        let hit = r.args.iter().enumerate().any(|(i, a)| {
            matches!(a, quartzite_front::RunArg::Handle(h) if h == object)
                && task
                    .params
                    .get(i)
                    .is_some_and(|p| matches!(p.ty, quartzite_front::ParamTy::Shared(_)))
                && writes(&task.body, i)
        });
        if !hit {
            continue;
        }
        out.push(task_name(name));
        let level = contexts
            .iter()
            .find(|c| &c.name == name)
            .and_then(|c| c.dispatched_by.as_ref())
            .and_then(|d| contexts.iter().find(|c| &c.name == d))
            .and_then(|c| c.level);
        ceiling = match (ceiling, level) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }
    (out, ceiling)
}

/// The task name of a `ctx.<task>` context name (`ctx.<task>.2` for a second instance).
fn task_name(ctx: &Symbol) -> Symbol {
    let t = ctx.as_str().strip_prefix("ctx.").unwrap_or(ctx.as_str());
    Symbol::new(t)
}

/// The level of the dispatch context that runs the task context `name`: 0 is the most urgent;
/// `None` for a task no dispatch context runs (21.1).
pub(crate) fn task_level(contexts: &[Context], name: &Symbol) -> Option<u32> {
    contexts
        .iter()
        .find(|c| &c.name == name)
        .and_then(|c| c.dispatched_by.as_ref())
        .and_then(|d| contexts.iter().find(|c| &c.name == d))
        .and_then(|c| c.level)
}

/// The level of the most urgent dispatch context that runs a task naming the `shared` object
/// `object` in its `run` line and preempts the task context `this` (21.1, N14-L467, N14-L468): it
/// may run between two accesses of `this`, and the lock body of `this` raises to its level so
/// that it is masked. `None` when no context more urgent than `this` names the object. A task no
/// dispatch context runs cannot preempt; any dispatched task preempts it.
pub(crate) fn urgent_ceiling(
    items: &Items,
    contexts: &[Context],
    object: &Symbol,
    this: &Symbol,
) -> Option<u32> {
    let mine = task_level(contexts, this);
    let tasks = contexts.iter().filter(|c| c.kind == ContextKind::Task);
    items
        .runs
        .iter()
        .zip(tasks)
        .filter_map(|(r, c)| {
            let names = r
                .args
                .iter()
                .any(|a| matches!(a, quartzite_front::RunArg::Handle(h) if h == object));
            let theirs = task_level(contexts, &c.name)?;
            let urgent = match mine {
                Some(m) => theirs < m,
                None => true,
            };
            (names && &c.name != this && urgent).then_some(theirs)
        })
        .min()
}
