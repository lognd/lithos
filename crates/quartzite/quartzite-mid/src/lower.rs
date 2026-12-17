//! Stages 4 to 6: every unit but `startup`, and the boot plan (package WP-M3; quartzite 29.5.5).
//!
//! `lower` reads the checked program, the graph, the board and the facts into an
//! [`RtInput`](crate::rt::RtInput) (every quantity an exact `Ratio`), writes the generated units with
//! [`rt::generate`](crate::rt::generate) and one `ctx.<name>` unit per program context with
//! `body::task_unit`, and returns them in the unit order of 29.5.5: `rt.boot`, the generated
//! contexts most urgent first, the program contexts in `run` order, `rt.panic`.

use quartzite_front::{
    Board, CacheFact, Checked, ClockPlan, FactDb, Identity, Masking, ParamTy, PeripheralFact,
    PolicyValue, RegionFact, RegisterFact, RevisionId, RunArg, SeqStep, VectorFact,
};
use quartzite_lir::{LirSpace, LirUnit, SpanPos, Symbol};
use regolith_diag::Diagnostic;

use crate::body::{
    BodyInput, Cost, FnBind, FnInput, LockRegion, PinWrite, PwmBind, Raise, fn_symbol, fn_unit,
    fn_unit_name, output_ops, task_unit_regions,
};
use crate::graph::Graph;
use crate::rt::{
    self, BudgetIn, ClockIn, IdentityIn, Ratio, RevisionIn, RootIn, RtFacts, RtInput, RtSeq,
    RtStep, RunIn, StrapIn, TickIn,
};
use crate::sensors::{count_binds, handle_params, sensor_binds};
use crate::types::{ContextKind, Lowered, MidDefect, MidFailure};

fn unsupported(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Unsupported(what.into()))
}

fn internal(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Internal(what.into()))
}

/// The divider of each prescaler value of a watchdog: the `divide` entry (N14-Q254) of its block
/// for the second parameter of its `start(w, prescaler, reload)` sequence, which 29.5.5
/// `kick_window` reads. A block that states no entry for it is `Q07009 hardware_absent`.
fn watchdog_dividers(facts: &FactDb, watchdog: &Symbol) -> Result<Vec<u64>, MidFailure> {
    let w = facts
        .peripheral(watchdog)
        .ok_or_else(|| internal(format!("no peripheral row `{watchdog}`")))?;
    let absent = |thing: String| {
        MidFailure::User(vec![
            Diagnostic::new("Q07009".parse().expect("a registered literal code"))
                .arg("name", watchdog.to_string())
                .arg("layer", "block")
                .arg("owner", w.block.to_string())
                .arg("thing", thing),
        ])
    };
    let start = facts
        .sequence(&w.block, &Symbol::new("start"))
        .ok_or_else(|| absent("sequence start".to_owned()))?;
    let prescaler = start
        .params
        .get(1)
        .ok_or_else(|| absent("a prescaler parameter of start".to_owned()))?;
    facts
        .divide(&w.block, prescaler)
        .map(|d| d.by.clone())
        .ok_or_else(|| absent(format!("divide {prescaler}")))
}

/// The solved clock as the generated units read it: the whole `apply` list (N14-Q253).
fn clock_in(p: &ClockPlan) -> Result<ClockIn, MidFailure> {
    Ok(ClockIn {
        apply: p.apply.clone(),
        sysclk_hz: Ratio::from_canonical(&p.sysclk_hz.to_canonical())
            .ok_or_else(|| unsupported("sysclk"))?,
    })
}

/// The facts the generated units read, answered by the compiled fact files.
struct View<'a>(&'a FactDb);

impl RtFacts for View<'_> {
    fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact> {
        self.0.peripheral(name)
    }
    fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact> {
        self.0.register(block, reg)
    }
    fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<RtSeq> {
        let s = self.0.sequence(block, name)?;
        let steps = s
            .steps
            .iter()
            .map(|st| match st {
                SeqStep::Write { target, value } => Some(RtStep::Write {
                    target: target.clone(),
                    value: value.clone(),
                }),
                SeqStep::WriteParam { param, value } => Some(RtStep::WriteParam {
                    param: *param,
                    value: value.clone(),
                }),
                SeqStep::Await {
                    target,
                    equals,
                    within_s,
                } => Some(RtStep::Await {
                    target: target.clone(),
                    equals: equals.clone(),
                    within_s: Ratio::from_canonical(&within_s.to_canonical())?,
                }),
            })
            .collect::<Option<Vec<_>>>()?;
        Some(RtSeq {
            params: s.params.clone(),
            steps,
            settle: s.settle,
        })
    }
    fn vector(&self, source: &Symbol) -> Option<&VectorFact> {
        self.0.vector(source)
    }
    fn vector_words(&self) -> u32 {
        self.0.vector_words()
    }
    fn level_value(&self, level: u32) -> Option<u64> {
        self.0.level_value(level)
    }
    fn cache(&self, name: &Symbol) -> Option<&CacheFact> {
        self.0.cache(name)
    }
}

/// What `startup.identity: check` reads: the revision id against the `silicon_rev` set, and the
/// board's strap pins (quartzite 16.2). The first S1 step returns each strap pin to its reset mode,
/// which only an `analog` reset mode lets it do with the `mode_analog` sequence.
fn identity_in(board: &Board, facts: &FactDb) -> Result<IdentityIn, MidFailure> {
    let revision = match facts.revision_id() {
        Some(RevisionId::Readable { read, map }) => {
            let set = facts.silicon_rev();
            let accepted: Vec<u64> = map
                .iter()
                .filter(|(_, name)| set.is_empty() || set.contains(name))
                .map(|(code, _)| *code)
                .collect();
            if accepted.is_empty() {
                return Err(unsupported(
                    "a `silicon_rev` set naming no code of `revision_id`",
                ));
            }
            Some(RevisionIn {
                read: read.clone(),
                accepted,
            })
        }
        Some(RevisionId::Unreadable(_)) => None,
        None => return Err(internal("startup.identity: check without a `revision_id`")),
    };
    let strap = match board.identity() {
        Some(Identity::Strap { pins, levels }) => {
            if facts.gpio_reset_mode().map(Symbol::as_str) != Some("analog") {
                return Err(unsupported(
                    "a strap read on a part whose gpio_reset_mode is not analog",
                ));
            }
            let settle = facts
                .input_settle()
                .ok_or_else(|| internal("a strap read without `input_settle`"))?;
            Some(StrapIn {
                pins: pins.clone(),
                levels: levels.clone(),
                settle_s: Ratio::from_canonical(&settle.to_canonical())
                    .ok_or_else(|| unsupported("input_settle"))?,
            })
        }
        Some(Identity::Other(kind)) => {
            return Err(unsupported(format!("a board identity of kind `{kind}`")));
        }
        None => None,
    };
    Ok(IdentityIn { revision, strap })
}

/// The band `(lo, hi)` of the kernel clock of `periph` in the solved clock.
fn kernel_band(
    facts: &FactDb,
    plan: Option<&ClockPlan>,
    periph: &Symbol,
) -> Result<(Ratio, Ratio), MidFailure> {
    let p = facts
        .peripheral(periph)
        .ok_or_else(|| internal(format!("no peripheral row `{periph}`")))?;
    let k = p
        .kernel
        .as_ref()
        .ok_or_else(|| unsupported(format!("`{periph}` states no kernel clock")))?;
    let plan = plan.ok_or_else(|| unsupported(format!("`{periph}` with no solved clock")))?;
    let c = plan
        .clocks
        .iter()
        .find(|c| &c.name == k)
        .ok_or_else(|| unsupported(format!("kernel clock `{k}` not in the solved clock")))?;
    Ok((
        Ratio::from_canonical(&c.lo_hz.to_canonical())
            .ok_or_else(|| unsupported(format!("kernel clock `{k}`")))?,
        Ratio::from_canonical(&c.hi_hz.to_canonical())
            .ok_or_else(|| unsupported(format!("kernel clock `{k}`")))?,
    ))
}

/// Read the checked program, the graph and the board into the input of the generated units.
#[allow(clippy::too_many_lines)] // one field after another
fn resolve(c: &Checked, g: &Graph, board: &Board, facts: &FactDb) -> Result<RtInput, MidFailure> {
    let items = &c.items;
    let rt = items
        .runtime
        .as_ref()
        .ok_or_else(|| internal("no `runtime` block after stage 3"))?;
    let missing = |key: &str| internal(format!("`runtime {{ {key}: }}` missing after stage 3"));
    let arch = facts.arch();
    let (stack_region, _, _) = rt.stack.as_ref().ok_or_else(|| missing("stack"))?;
    let region = facts
        .region(stack_region)
        .ok_or_else(|| internal(format!("no region `{stack_region}`")))?;

    let core_clock = board
        .sysclk_hz()
        .map_err(|_| unsupported("a board with two or more run core clocks"))?;
    let plan = match core_clock {
        None => None,
        Some(hz) => Some(facts.clock_plan(&hz).map_err(MidFailure::User)?),
    };
    let clock = plan.map(clock_in).transpose()?;

    let identity_check = items.policy.entries.iter().any(|e| {
        e.key.as_str() == "startup.identity"
            && matches!(&e.value, PolicyValue::Word(w) if w.as_str() == "check")
    });
    let identity = if identity_check {
        Some(identity_in(board, facts)?)
    } else {
        None
    };

    let tasks: Vec<_> = g
        .contexts()
        .iter()
        .filter(|x| x.kind == ContextKind::Task)
        .collect();
    if tasks.len() != items.runs.len() {
        return Err(internal(format!(
            "{} program contexts for {} run lines",
            tasks.len(),
            items.runs.len()
        )));
    }
    let mut runs = Vec::new();
    for (ctx, run) in tasks.iter().zip(&items.runs) {
        runs.push(RunIn {
            context: ctx.name.clone(),
            every_s: Ratio::from_canonical(&run.every_s.to_canonical())
                .ok_or_else(|| unsupported("run period"))?,
            deadline_s: Ratio::from_canonical(&run.deadline_s.to_canonical())
                .ok_or_else(|| unsupported("run deadline"))?,
            budget_s: Ratio::from_canonical(&run.budget_s.to_canonical())
                .ok_or_else(|| unsupported("run budget"))?,
        });
    }

    let mut pins = Vec::new();
    for run in &items.runs {
        for net in run.args.iter().filter_map(RunArg::net) {
            if pins
                .iter()
                .any(|p: &quartzite_front::PinFact| &p.net == net)
            {
                continue;
            }
            let p = board
                .pin(net)
                .ok_or_else(|| internal(format!("net `{net}` not bound by the board")))?;
            pins.push(p.clone());
        }
    }

    let tick = match &rt.tick {
        None => None,
        Some(t) => Some(TickIn {
            timer: t.timer.clone(),
            hz: Ratio::from_canonical(&t.hz.to_canonical())
                .ok_or_else(|| unsupported("tick rate"))?,
            kernel_hz: kernel_band(facts, plan, &t.timer)?,
        }),
    };
    let budget = match &rt.budget_timer {
        None => None,
        Some(b) => Some(BudgetIn {
            timer: b.clone(),
            kernel_hi_hz: kernel_band(facts, plan, b)?.1,
        }),
    };
    let root = match &items.root {
        None => None,
        Some(r) => Some(RootIn {
            watchdog: r.watchdog.clone(),
            every_s: Ratio::from_canonical(&r.every_s.to_canonical())
                .ok_or_else(|| unsupported("kick period"))?,
            leaves: r.leaves.clone(),
            kernel_hi_hz: kernel_band(facts, plan, &r.watchdog)?.1,
            dividers: watchdog_dividers(facts, &r.watchdog)?,
        }),
    };

    Ok(RtInput {
        isa: arch.isa.clone(),
        atomic_width: arch.atomic_width,
        vector_base: rt.vectors.as_ref().and(arch.vector_base.clone()),
        ram: (region.space.clone(), region.space_bits),
        init: rt.init.clone(),
        idle: rt.idle.ok_or_else(|| missing("idle"))?,
        reset_cause: facts.reset_cause().cloned(),
        identity,
        caches: rt.cache.clone().unwrap_or_default(),
        clock,
        contexts: g.contexts().to_vec(),
        taken: g.taken().to_vec(),
        unused: board.unused(),
        pins,
        pwm: crate::pwm::timers(items, facts)?,
        adc: crate::adc::converters(items, facts)?,
        count: crate::count::counters(items),
        usart: crate::usart::ports(items),
        i2c: crate::i2c::ports(items),
        spi: crate::spi::ports(items),
        tick,
        budget,
        runs,
        root,
    })
}

/// The `&ResetCause` parameters of `task`, by index: each is bound to the top-level
/// `let <x> = board.reset_cause;` (16.2). No body form reads a cause (the typer has none), so the
/// runtime latches nothing for it and the report says `not latched (bound, never read)`.
///
/// # Errors
/// `MidDefect::Unsupported` when the argument names a `let` that is no reset cause.
fn cause_binds(
    items: &quartzite_front::Items,
    task: &quartzite_front::Task,
    run: &quartzite_front::Run,
) -> Result<Vec<usize>, MidFailure> {
    let mut out = Vec::new();
    for (i, p, h) in handle_params(task, run, |t| {
        matches!(t, quartzite_front::ParamTy::ResetCause)
    })? {
        let is_cause = items
            .lets
            .iter()
            .any(|l| &l.name == h && l.value == quartzite_front::LetValue::ResetCause);
        if !is_cause {
            return Err(unsupported(format!(
                "parameter `{}` is `&ResetCause` but is bound to `{h}`, which is no reset cause \
                 (Q25205 quantity_type_mismatch; the front does not check run argument types yet)",
                p.name
            )));
        }
        out.push(i);
    }
    Ok(out)
}

/// The `Pwm` and `Saturating<..>` parameters of `task`, bound to the channels the `run` line passes:
/// the holding-register write of each channel is the register of its `duty<n>` sequence (D15).
fn pwm_binds(
    items: &quartzite_front::Items,
    task: &quartzite_front::Task,
    run: &quartzite_front::Run,
    facts: &FactDb,
) -> Result<Vec<PwmBind>, MidFailure> {
    use quartzite_front::{LetValue, ParamTy};
    let mut out = Vec::new();
    for (i, _, h) in handle_params(task, run, |t| {
        matches!(t, ParamTy::Pwm | ParamTy::Saturating(_))
    })? {
        let value =
            |n: &regolith_diag::Symbol| items.lets.iter().find(|l| &l.name == n).map(|l| &l.value);
        let (names, max): (Vec<_>, _) = match value(h) {
            Some(LetValue::PwmChannel(_)) => (vec![h.clone()], None),
            Some(LetValue::Pwm3(g)) => (g.channels.to_vec(), Some(g.max.clone())),
            _ => return Err(internal(format!("`{h}` is no PWM handle after stage 3"))),
        };
        let mut take = None;
        let mut writes = Vec::new();
        for n in &names {
            let Some(LetValue::PwmChannel(c)) = value(n) else {
                return Err(internal(format!("`{n}` is no PWM channel after stage 3")));
            };
            take = items.lets.iter().find_map(|l| match &l.value {
                LetValue::PwmTimer(t) if t.timer == c.timer => Some(t.clone()),
                _ => None,
            });
            let per = facts
                .peripheral(&c.timer)
                .ok_or_else(|| internal("a taken timer without a peripheral row"))?;
            let seq = facts
                .sequence(
                    &per.block,
                    &regolith_diag::Symbol::new(format!("duty{}", c.channel)),
                )
                .ok_or_else(|| {
                    unsupported(format!(
                        "block `{}` without a `duty{}` sequence",
                        per.block, c.channel
                    ))
                })?;
            let [quartzite_front::SeqStep::Write { target, .. }] = seq.steps.as_slice() else {
                return Err(unsupported(format!(
                    "sequence `duty{}` is not one register write",
                    c.channel
                )));
            };
            let reg = facts
                .register(&per.block, &target.reg)
                .ok_or_else(|| internal(format!("register `{}` not found", target.reg)))?;
            writes.push(PinWrite {
                addr: per.base + reg.offset,
                value: 0,
                bits: reg.bits,
            });
        }
        let space = items
            .lets
            .iter()
            .find_map(|l| match &l.value {
                LetValue::PwmChannel(c) => facts.peripheral(&c.timer).map(|p| p.space.clone()),
                _ => None,
            })
            .ok_or_else(|| internal("no timer space"))?;
        let take = take.ok_or_else(|| internal("a channel without its timer take"))?;
        out.push(PwmBind {
            param: u32::try_from(i).unwrap_or(u32::MAX),
            take,
            writes,
            space,
            max,
        });
    }
    Ok(out)
}

/// The region named by `runtime { frames: }`; `missing` builds the refusal when there is none.
fn frames_region<'a>(
    c: &Checked,
    facts: &'a FactDb,
    missing: impl FnOnce() -> MidFailure,
) -> Result<&'a RegionFact, MidFailure> {
    let name = c
        .items
        .runtime
        .as_ref()
        .and_then(|r| r.frames.as_ref())
        .ok_or_else(missing)?;
    facts
        .region(name)
        .ok_or_else(|| internal(format!("no region `{name}`")))
}

/// The unit `rt.shared`: one item `@rt.shared.<name>` per `shared` object, in the `frames:` region
/// (29.5.5 Runtime data; none when the program has no shared object).
fn shared_unit(c: &Checked, facts: &FactDb) -> Result<Option<LirUnit>, MidFailure> {
    let objects = crate::shared::objects(&c.items, facts.arch().atomic_width)
        .map_err(|r| MidFailure::Defect(MidDefect::UnsupportedAt(r)))?;
    if objects.is_empty() {
        return Ok(None);
    }
    let frames = frames_region(c, facts, || {
        unsupported("a `shared` object needs `runtime { frames: }` to place it")
    })?;
    let name = Symbol::new("rt.shared");
    Ok(Some(LirUnit {
        name: name.clone(),
        context: name,
        spaces: vec![LirSpace {
            name: frames.space.clone(),
            bits: frames.space_bits,
            stack: false,
        }],
        data: objects.iter().map(|o| o.data(&frames.space)).collect(),
        fns: Vec::new(),
        bounds: Vec::new(),
        ranges: Vec::new(),
        windows: Vec::new(),
        spans: Vec::new(),
    }))
}

/// One unit `fn.<name>` per typed `fn` (N14-L450): the exact program of the body, lowered. The
/// result block pointer is an address of the `frames:` space; a program with a typed `fn` and no
/// `frames:` has no space to put a result in and is refused.
fn fn_units(c: &Checked, facts: &FactDb) -> Result<Vec<LirUnit>, Vec<MidFailure>> {
    let typed: Vec<_> = c.items.fns.iter().filter(|f| f.typed.is_some()).collect();
    if typed.is_empty() {
        return Ok(Vec::new());
    }
    let frames = frames_region(c, facts, || {
        unsupported("a typed `fn` needs `runtime { frames: }` for its results")
    })
    .map_err(|e| vec![e])?;
    let lowered: Vec<Result<LirUnit, MidFailure>> = typed
        .into_iter()
        .filter_map(|f| f.typed.as_ref().map(|t| (f, t)))
        .map(|(f, t)| {
            let (unit, sym) = (fn_unit_name(&f.name), fn_symbol(&f.name));
            fn_unit(&FnInput {
                unit: &unit,
                context: &unit,
                sym: &sym,
                ir: &t.ir,
                space: (&frames.space, frames.space_bits),
                at: SpanPos::Generated(Symbol::new("fn")),
            })
            .map_err(|e| match e {
                MidFailure::Defect(MidDefect::Unsupported(w)) => {
                    unsupported(format!("`fn {}` is typed but not lowered: {w}", f.name))
                }
                other => other,
            })
        })
        .collect();
    let mut units = Vec::new();
    let mut refused = Vec::new();
    for r in lowered {
        match r {
            Ok(u) => units.push(u),
            Err(e) => refused.push(e),
        }
    }
    if refused.is_empty() {
        Ok(units)
    } else {
        Err(refused)
    }
}

/// Lower a checked program and its generated runtime to `LIR@1`.
///
/// # Errors
/// [`MidFailure::User`] for a stage 4 to 6 code (`Q07121 fact_clock_node_missing` from the solved
/// clock); `MidDefect::Unsupported` naming a construct outside the subset (a masked region, 29.5.5
/// Intrinsic shapes; a period that is not a whole number of ticks); `MidDefect::Internal` when the
/// graph or the front end broke an invariant.
// frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/quartzite-mid/tests/units.rs::every_unit_of_blinky_passes_verify_all_and_holds_no_mask_or_float
#[allow(clippy::too_many_lines)] // one stage after another, per task
pub fn lower(c: &Checked, g: &Graph, board: &Board, facts: &FactDb) -> Result<Lowered, MidFailure> {
    lower_all(c, g, board, facts).map_err(|mut all| all.swap_remove(0))
}

/// [`lower`] with every refusal of one pass, not the first only (a refusal of one task does not
/// hide the next task's, the shared object's or a typed `fn`'s). The first element is what
/// [`lower`] returns; the list is never empty on `Err`. `qz check` prints all of them (R1).
///
/// # Errors
/// Every [`MidFailure`] a task, the shared unit or a typed `fn` raises, in the order of `lower`.
#[allow(clippy::too_many_lines)] // one stage after another, per task
pub fn lower_all(
    c: &Checked,
    g: &Graph,
    board: &Board,
    facts: &FactDb,
) -> Result<Lowered, Vec<MidFailure>> {
    let mut refused: Vec<MidFailure> = Vec::new();
    let input = resolve(c, g, board, facts).map_err(|e| vec![e])?;
    let out = rt::generate(&input, &View(facts)).map_err(|e| vec![e])?;

    let fn_binds: Vec<FnBind> = c.items.fns.iter().filter_map(FnBind::of).collect();
    let mut ctx_units = Vec::new();
    let mut region_lines = Vec::new();
    let tasks = g.contexts().iter().filter(|x| x.kind == ContextKind::Task);
    for (ctx, run) in tasks.zip(&c.items.runs) {
        let one = || -> Result<(LirUnit, Vec<String>), MidFailure> {
            // `frames:` is needed only where a task keeps state (a program with no context, the
            // baseline image of 20.0, writes none; stage 3 reports it missing where a run needs it).
            let frames = frames_region(c, facts, || {
                internal("`runtime { frames: }` missing after stage 3")
            })?;
            let task = c
                .items
                .tasks
                .iter()
                .find(|t| t.name == run.task)
                .ok_or_else(|| internal(format!("run of an unknown task `{}`", run.task)))?;
            decimal_scale_refused(task)?;
            let sensors = sensor_binds(&c.items, task, run, board, facts)?;
            let counts = count_binds(&c.items, task, run, facts)?;
            let objects = crate::shared::objects(&c.items, facts.arch().atomic_width)
                .map_err(|r| MidFailure::Defect(MidDefect::UnsupportedAt(r)))?;
            let mut latest_binds = crate::shared::latest_binds(&c.items, &objects, task, run)?;
            for l in &mut latest_binds {
                let ceiling =
                    crate::graph::urgent_ceiling(&c.items, g.contexts(), &l.object, &ctx.name);
                l.preempted = ceiling.is_some();
                l.raise = ceiling.map_or(Raise::Unneeded, |k| raise_for(facts, k));
                l.cost = cost_model(board, facts);
            }
            let causes = cause_binds(&c.items, task, run)?;
            let bound = |i: usize| {
                causes.contains(&i)
                    || sensors.iter().any(|s| usize::try_from(s.param) == Ok(i))
                    || latest_binds
                        .iter()
                        .any(|s| usize::try_from(s.param) == Ok(i))
                    || counts.iter().any(|s| usize::try_from(s.param) == Ok(i))
            };
            if let Some((_, p)) = task.params.iter().enumerate().find(|(i, p)| {
                !(matches!(
                    p.ty,
                    ParamTy::Output | ParamTy::Pwm | ParamTy::Saturating(_)
                ) || bound(*i))
            }) {
                let typed = task
                    .body
                    .iter()
                    .any(|s| matches!(s, quartzite_front::Stmt::Bind { .. }));
                let why = match (&p.ty, typed) {
                    (ParamTy::Latest(_) | ParamTy::Shared(_), _) => {
                        "it is bound to no `shared` object, so its `get` or `write` has nothing to reach (12.5, 21.1)"
                    }
                    (_, true) => {
                        "its readings and calls are typed, but a reading carries the scale and error \
                     bound of its sense chain (open hole H4), so no body is lowered"
                    }
                    (_, false) => {
                        "the graph and the periods read it, but the sensor and shared-object bodies of \
                     12.1 and 12.5 are not lowered"
                    }
                };
                return Err(unsupported(format!(
                    "the body of task `{}`, whose parameter `{}` is a handle (`{}`): {why}",
                    task.name,
                    p.name,
                    p.ty.spelling()
                )));
            }
            let pwms = pwm_binds(&c.items, task, run, facts)?;
            let mut outputs = Vec::new();
            for net in run.args.iter().filter_map(RunArg::net) {
                let pin = board
                    .pin(net)
                    .ok_or_else(|| internal(format!("net `{net}` not bound by the board")))?;
                outputs.push(output_ops(pin, facts)?);
            }
            let (unit, regions) = task_unit_regions(&BodyInput {
                unit: &ctx.name,
                task,
                outputs: &outputs,
                pwms: &pwms,
                sensors: &sensors,
                fns: &fn_binds,
                counts: &counts,
                latest_binds: &latest_binds,
                consts: &c.items.consts,
                space: (&frames.space, frames.space_bits),
                period_s: Some(&run.every_s),
            })?;
            Ok((unit, regions.iter().map(LockRegion::report).collect()))
        };
        match one() {
            Ok((unit, lines)) => {
                ctx_units.push(unit);
                region_lines.extend(lines);
            }
            Err(e) => refused.push(e),
        }
    }

    let shared = match shared_unit(c, facts) {
        Ok(u) => u,
        Err(e) => {
            refused.push(e);
            None
        }
    };
    let fns = match fn_units(c, facts) {
        Ok(u) => u,
        Err(e) => {
            refused.extend(e);
            Vec::new()
        }
    };
    if !refused.is_empty() {
        return Err(refused);
    }
    let mut units = vec![out.boot];
    units.extend(shared);
    units.extend(fns);
    units.extend(out.levels);
    units.extend(ctx_units);
    units.push(out.panic);
    Ok(Lowered {
        units,
        foreign: Vec::new(),
        boot: out.plan,
        regions: region_lines,
    })
}

/// The raise of a `lock` body whose most urgent preempting context runs at the derived level
/// `level` (21.1, N14-L468). `masking: threshold` is `BASEPRI`, which masks the priorities
/// numerically at or above its value; a value of 0 disables masking, so a ceiling at the field
/// value 0 cannot be raised to. `source_set` and `global` are not built.
fn raise_for(facts: &FactDb, level: u32) -> Raise {
    match facts.arch().masking {
        Masking::Threshold => match facts.level_value(level) {
            Some(v) if v != 0 => u32::try_from(v).map_or_else(
                |_| Raise::Refused(format!("the level value {v} is too wide")),
                Raise::Basepri,
            ),
            Some(_) => Raise::Refused(format!(
                "the ceiling is level {level}, whose priority value is 0, and a threshold of 0 \
                 masks nothing (the `masking: threshold` of the architecture)"
            )),
            None => Raise::Refused(format!(
                "the ceiling is level {level}, which the part has no priority value for"
            )),
        },
        Masking::SourceSet => {
            Raise::Refused("the `masking: source_set` of the architecture is not built".to_owned())
        }
        Masking::Global => {
            Raise::Refused("the `masking: global` of the architecture is not built".to_owned())
        }
    }
}

/// The cycle rows of the architecture and the core clock of the board (27.4, N14-L468).
fn cost_model(board: &Board, facts: &FactDb) -> Cost {
    let arch = facts.arch();
    Cost {
        arch: arch.isa.as_str().to_owned(),
        rows: arch
            .instructions
            .iter()
            .map(|i| (i.row.clone(), i.cycles_lo, i.cycles_hi))
            .collect(),
        sysclk_hz: board.sysclk_hz().ok().flatten(),
    }
}

/// A `state` or `let` of a decimal scale (`pct<u16>`, `Num.dec` != 0, N14-L491) reaches the mid end
/// only through the one place that is built, a single channel duty (`body/duty.rs`). Everywhere
/// else the mid end reads `Num.frac` alone, so a decimal-scaled value is refused here by name and
/// never lowered as an integer count (fail closed; the mid lowering is queued, N14-L492).
fn decimal_scale_refused(task: &quartzite_front::Task) -> Result<(), MidFailure> {
    use quartzite_front::Ty;
    let tys = task
        .states
        .iter()
        .map(|s| (&s.ty, s.span.clone()))
        .chain(task.locals.iter().map(|l| (&l.ty, l.span.clone())));
    for (ty, span) in tys {
        if let Ty::Num(n) = ty {
            #[allow(clippy::collapsible_if)] // keeps the refusal body one block
            if n.dec != 0 {
                return Err(MidFailure::Defect(MidDefect::UnsupportedAt(
                    quartzite_front::Refusal {
                        form: "pct".to_owned(),
                        span,
                        what: "a decimal-scaled value (`pct<u16>`, 1/100 percent per count, N14-L491) \
                               reaches the mid end, which is not built for it (N14-L492); the front \
                               checks it, the lowering is queued"
                            .to_owned(),
                    },
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Ticket ~QN4FGE8: what `lower` reads of the IC-QZ bump, over the G474 fixture set.

    use super::{RtFacts, View, clock_in, watchdog_dividers};
    use crate::rt::RtStep;
    use crate::types::MidFailure;
    use quartzite_front::{FactDb, File, SeqRef, compile_facts};
    use quartzite_lir::Symbol;

    const G4: &str = "conformance/quartzite/_fixtures/g4";

    fn g4() -> FactDb {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut names: Vec<String> = std::fs::read_dir(root.join(G4))
            .expect("the g4 fixtures")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let files: Vec<(String, Vec<u8>)> = names
            .into_iter()
            .map(|n| {
                let p = format!("{G4}/{n}");
                let b = std::fs::read(root.join(&p)).expect("a fact file");
                (p, b)
            })
            .collect();
        let refs: Vec<File<'_>> = files
            .iter()
            .map(|(p, b)| File { path: p, bytes: b })
            .collect();
        compile_facts(&refs).expect("the g4 facts compile")
    }

    fn s(x: &str) -> Symbol {
        Symbol::new(x)
    }

    #[test]
    fn the_settle_count_comes_from_the_fact() {
        let db = g4();
        let v = View(&db);
        let pll = v
            .sequence(&s("RCC_G4"), &s("sysclk_pll_170"))
            .expect("sysclk_pll_170");
        assert_eq!(pll.settle, Some(170));
        let div = v.sequence(&s("RCC_G4"), &s("ahb_div2")).expect("ahb_div2");
        assert_eq!(div.settle, None);
    }

    #[test]
    fn the_gpio_mode_and_rcc_enable_sequences_reach_the_runtime() {
        let db = g4();
        let v = View(&db);
        for n in ["mode_output", "mode_analog"] {
            assert!(v.sequence(&s("GPIO_V2"), &s(n)).is_some(), "{n}");
        }
        let en = v.sequence(&s("RCC_G4"), &s("enable")).expect("enable");
        assert!(matches!(
            en.steps.as_slice(),
            [RtStep::WriteParam { param: 1, .. }]
        ));
    }

    #[test]
    fn the_clock_input_carries_the_whole_apply_list() {
        let db = g4();
        // 170 MHz built from the fixture's 1 kHz tick: this crate does not depend on `regolith-num`.
        let khz = db
            .runtime_default()
            .and_then(|r| r.tick.as_ref())
            .expect("tick")
            .hz
            .clone();
        let mhz = khz.checked_mul(&khz).expect("1 MHz");
        let mut f = mhz.clone();
        for _ in 1..170 {
            f = f.checked_add(&mhz).expect("170 MHz");
        }
        let plan = db.clock_plan(&f).expect("run_170mhz");
        let c = clock_in(plan).expect("clock");
        let r = |p: &str, q: &str| SeqRef {
            peripheral: s(p),
            sequence: s(q),
        };
        assert_eq!(
            c.apply,
            vec![
                r("rcc", "ahb_div2"),
                r("pwr", "boost_on"),
                r("flash_if", "latency_4ws"),
                r("rcc", "sysclk_pll_170"),
                r("rcc", "ahb_div1"),
            ]
        );
    }

    #[test]
    fn the_watchdog_dividers_come_from_the_divide_fact() {
        let db = g4();
        assert_eq!(
            watchdog_dividers(&db, &s("iwdg")).expect("dividers"),
            vec![4, 8, 16, 32, 64, 128, 256, 256]
        );
        // A watchdog whose `start` prescaler has no `divide` entry: `Q07009 hardware_absent`.
        match watchdog_dividers(&db, &s("tim6")) {
            Err(MidFailure::User(d)) => assert_eq!(d[0].code().to_string(), "Q07009"),
            other => panic!("{other:?}"),
        }
    }
}
