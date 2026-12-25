//! From the forms of the parsed files to the fact records of IC-QZ (quartzite 16.1b).

// The helpers read `key: value` items; `k`, `v`, `p` are those throughout.
#![allow(clippy::many_single_char_names)]

use regolith_diag::{Diagnostic, Symbol};
use regolith_num::Exact;

use super::syntax::{At, E, FieldDecl, Form, Item, Parsed, Step, V, code, int_of};
use super::{FactDb, RefusedSequence};
use crate::types::{
    Access, ArchFacts, CacheFact, ClockPlan, DeadSegment, DeadTimeFact, DivideFact, FieldFact,
    FieldRef, Fpu, FrontDefect, FrontFailure, GeneratorFact, IdleMode, ImageFact, Init,
    InstructionFact, KernelClock, Masking, Panic, PeripheralFact, PwmCap, RegionFact, RegisterFact,
    ResetCauseFact, ResultFact, RevisionId, RouteFact, Runtime, SampleFact, SeqRef, SeqStep,
    SeqTarget, SeqValue, SequenceFact, TaskLevel, TimeCap, Timing, TimingFact, VectorFact,
    WatchdogStart,
};

type R<T> = Result<T, FrontFailure>;

fn unsupported<T>(what: impl Into<String>) -> R<T> {
    Err(FrontFailure::Defect(FrontDefect::Unsupported(what.into())))
}

/// The kind of a file, by its first entry.
enum Kind {
    Arch,
    Block(Symbol),
    Part,
}

fn kind(p: &Parsed) -> Kind {
    match p.forms.first().map(|a| &a.form) {
        Some(Form::Entry { key, .. }) if key == "arch" => Kind::Arch,
        Some(Form::Entry {
            key,
            val: V::Word(b),
        }) if key == "block" => Kind::Block(Symbol::new(b.clone())),
        _ => Kind::Part,
    }
}

/// The text of a name value: `tim6`, `spare(0)`, `scb.VTOR`.
pub(crate) fn render(v: &V) -> String {
    match v {
        V::Word(w) | V::Num(w) => w.clone(),
        V::Int(i) => format!("{i:#x}"),
        V::Str(s) => format!("\"{s}\""),
        V::Lead(m) => format!(".{m}"),
        V::Dot(b, m) => format!("{}.{m}", render(b)),
        V::Call(f, args) => {
            let a: Vec<String> = args
                .iter()
                .map(|(n, v)| {
                    n.as_ref()
                        .map_or_else(|| render(v), |n| format!("{n}: {}", render(v)))
                })
                .collect();
            format!("{}({})", render(f), a.join(", "))
        }
        V::Index(b, i) => format!("{}[{}]", render(b), render(i)),
        V::By(a, b) => format!("{} by {}", render(a), render(b)),
        V::Range(a, b, incl) => format!(
            "{}{}{}",
            render(a),
            if *incl { "..=" } else { ".." },
            render(b)
        ),
        V::List(items) => format!(
            "[{}]",
            items.iter().map(render).collect::<Vec<_>>().join(", ")
        ),
        V::Rec(_) => "{ .. }".to_owned(),
    }
}

fn word(v: &V, ctx: &str) -> R<String> {
    match v {
        V::Word(w) => Ok(w.clone()),
        _ => unsupported(format!("{ctx}: value `{}`", render(v))),
    }
}

/// A name: a word or a call of literal arguments (`spare(0)`).
fn name(v: &V, ctx: &str) -> R<Symbol> {
    match v {
        V::Word(_) | V::Call(..) => Ok(Symbol::new(render(v))),
        _ => unsupported(format!("{ctx}: name `{}`", render(v))),
    }
}

fn int(v: &V, ctx: &str) -> R<u64> {
    match v {
        V::Int(i) => Ok(*i),
        V::Num(s) => int_of(s).map_or_else(|| unsupported(format!("{ctx}: integer `{s}`")), Ok),
        _ => unsupported(format!("{ctx}: integer `{}`", render(v))),
    }
}

fn small<T: TryFrom<u64>>(v: &V, ctx: &str) -> R<T> {
    let i = int(v, ctx)?;
    T::try_from(i).map_or_else(|_| unsupported(format!("{ctx}: `{i}` out of range")), Ok)
}

/// An exact decimal without a unit: `12.5`.
fn number(v: &V, ctx: &str) -> R<Exact> {
    match v {
        V::Num(s)
            if s.chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '_') =>
        {
            let digits: String = s.chars().filter(|c| *c != '_').collect();
            Exact::from_decimal(&digits).or_else(|_| unsupported(format!("{ctx}: number `{s}`")))
        }
        _ => unsupported(format!("{ctx}: number `{}`", render(v))),
    }
}

/// A boolean fact: `true` or `false`. `yes` and `no` are refused with `Q07011`, located at the
/// byte `at` of `p` (the one strict reader of every boolean fact).
fn boolean(p: &Parsed, at: u32, v: &V, ctx: &str) -> R<bool> {
    match v {
        V::Word(w) if w == "true" => Ok(true),
        V::Word(w) if w == "false" => Ok(false),
        V::Word(w) if w == "yes" || w == "no" => {
            let d = Diagnostic::new(code("Q07011"))
                .arg(
                    "what",
                    format!(
                        "{ctx}: `{w}` is not a boolean fact; write `{}`",
                        if w == "yes" { "true" } else { "false" }
                    ),
                )
                .span(p.span(at));
            Err(FrontFailure::User(vec![d]))
        }
        _ => unsupported(format!("{ctx}: boolean `{}`", render(v))),
    }
}

/// A quantity in seconds or Hz: `2ms`, `170MHz`, `1.5s`.
pub(crate) fn quantity(s: &str) -> Option<(Exact, &str)> {
    let split = s.find(|c: char| c.is_ascii_alphabetic())?;
    let (num, unit) = s.split_at(split);
    let num: String = num.chars().filter(|c| *c != '_').collect();
    let (n, d): (i64, i64) = match unit {
        "s" | "Hz" => (1, 1),
        "ms" => (1, 1_000),
        "us" => (1, 1_000_000),
        "ns" => (1, 1_000_000_000),
        "kHz" => (1_000, 1),
        "MHz" => (1_000_000, 1),
        "GHz" => (1_000_000_000, 1),
        _ => return None,
    };
    let scale = Exact::ratio(n, d).ok()?;
    let v = Exact::from_decimal(&num).ok()?.checked_mul(&scale).ok()?;
    let kind = if unit.ends_with("Hz") { "Hz" } else { "s" };
    Some((v, kind))
}

fn qty(v: &V, want: &str, ctx: &str) -> R<Exact> {
    if let V::Num(s) = v
        && let Some((x, k)) = quantity(s)
        && k == want
    {
        return Ok(x);
    }
    unsupported(format!("{ctx}: quantity `{}`", render(v)))
}

// frob:accept DUP002 because="field_ref shares only its closing unsupported arm with the time and PWM capability readers"
fn field_ref(v: &V, ctx: &str) -> R<FieldRef> {
    match v {
        V::Dot(b, reg) => match &**b {
            V::Word(p) => Ok(FieldRef {
                peripheral: Symbol::new(p.clone()),
                reg: Symbol::new(reg.clone()),
                field: None,
            }),
            V::Dot(bb, r) => match &**bb {
                V::Word(p) => Ok(FieldRef {
                    peripheral: Symbol::new(p.clone()),
                    reg: Symbol::new(r.clone()),
                    field: Some(Symbol::new(reg.clone())),
                }),
                _ => unsupported(format!("{ctx}: field `{}`", render(v))),
            },
            _ => unsupported(format!("{ctx}: field `{}`", render(v))),
        },
        _ => unsupported(format!("{ctx}: field `{}`", render(v))),
    }
}

fn seq_ref(v: &V, ctx: &str) -> R<SeqRef> {
    match v {
        V::Dot(b, s) => match &**b {
            V::Word(p) => Ok(SeqRef {
                peripheral: Symbol::new(p.clone()),
                sequence: Symbol::new(s.clone()),
            }),
            _ => unsupported(format!("{ctx}: sequence `{}`", render(v))),
        },
        _ => unsupported(format!("{ctx}: sequence `{}`", render(v))),
    }
}

fn items<'v>(v: &'v V, ctx: &str) -> R<&'v [Item]> {
    match v {
        V::Rec(items) => Ok(items),
        _ => unsupported(format!("{ctx}: record `{}`", render(v))),
    }
}

/// The value of a keyed item, refusing an item with no value.
fn keyed<'v>(it: &'v Item, ctx: &str) -> R<(String, &'v V)> {
    let k = word(&it.key, ctx)?;
    match &it.val {
        Some(v) => Ok((k, v)),
        None => unsupported(format!("{ctx}: item `{k}` without a value")),
    }
}

/// `<row>: { cycles: n }` or `{ cycles: lo..=hi }`.
fn instruction(row: &str, v: &V, ctx: &str) -> R<InstructionFact> {
    let mut cycles = None;
    for it in items(v, ctx)? {
        let (k, v) = keyed(it, ctx)?;
        if k != "cycles" {
            return unsupported(format!("{ctx}: `{row}` item `{k}`"));
        }
        cycles = Some(match v {
            V::Range(a, b, incl) => {
                let (lo, hi) = (int(a, ctx)?, int(b, ctx)?);
                (lo, if *incl { hi } else { hi.saturating_sub(1) })
            }
            one => {
                let n = int(one, ctx)?;
                (n, n)
            }
        });
    }
    let Some((lo, hi)) = cycles else {
        return unsupported(format!("{ctx}: `{row}` states no cycles"));
    };
    if lo == 0 || hi < lo {
        return unsupported(format!("{ctx}: `{row}` cycles {lo}..={hi}"));
    }
    let n = |x: u64| u32::try_from(x).or_else(|_| unsupported(format!("{ctx}: cycles `{x}`")));
    Ok(InstructionFact {
        row: Symbol::new(row),
        cycles_lo: n(lo)?,
        cycles_hi: n(hi)?,
    })
}

fn lo_hi(v: &V, ctx: &str) -> R<(u64, u64)> {
    match v {
        V::Range(a, b, incl) => {
            let lo = int(a, ctx)?;
            let hi = int(b, ctx)?;
            Ok((lo, if *incl { hi + 1 } else { hi }))
        }
        _ => unsupported(format!("{ctx}: range `{}`", render(v))),
    }
}

/// `<base>[lo..hi]`.
fn slice(v: &V, ctx: &str) -> R<(String, u64, u64)> {
    match v {
        V::Index(b, r) => {
            let (lo, hi) = lo_hi(r, ctx)?;
            Ok((word(b, ctx)?, lo, hi))
        }
        _ => unsupported(format!("{ctx}: slice `{}`", render(v))),
    }
}

fn access(w: &str, ctx: &str) -> R<Access> {
    Ok(match w {
        "rw" => Access::Rw,
        "ro" => Access::Ro,
        "wo" => Access::Wo,
        "w1c" => Access::W1c,
        "w1s" => Access::W1s,
        "w0c" => Access::W0c,
        _ => return unsupported(format!("{ctx}: access `{w}`")),
    })
}

fn width(ty: &str, ctx: &str) -> R<u8> {
    if ty == "bool" {
        return Ok(1);
    }
    match ty.strip_prefix('u').and_then(|n| n.parse::<u8>().ok()) {
        Some(n) if (1..=64).contains(&n) => Ok(n),
        _ => unsupported(format!("{ctx}: field type `{ty}`")),
    }
}

/// The state of one build of a `FactDb`.
struct B {
    db: FactDb,
    diags: Vec<Diagnostic>,
    spaces: Vec<(Symbol, u8, bool)>,
    priority_bits: Option<u32>,
    have_arch: bool,
    /// The part facet read, and the span of its first form.
    have_part: Option<(usize, u32)>,
}

/// Compile the parsed files: the architecture file first, then the others in the order given.
pub(crate) fn build(files: &[Parsed]) -> R<FactDb> {
    let mut b = B {
        db: FactDb::empty(),
        diags: Vec::new(),
        spaces: Vec::new(),
        priority_bits: None,
        have_arch: false,
        have_part: None,
    };
    let mut order: Vec<&Parsed> = files
        .iter()
        .filter(|p| matches!(kind(p), Kind::Arch))
        .collect();
    order.extend(files.iter().filter(|p| !matches!(kind(p), Kind::Arch)));
    for p in order {
        match kind(p) {
            Kind::Arch => b.arch(p)?,
            Kind::Block(name) => b.block(p, &name)?,
            Kind::Part => {
                let i = files
                    .iter()
                    .position(|f| std::ptr::eq(f, p))
                    .unwrap_or_default();
                b.part(p, i)?;
            }
        }
    }
    b.finish(files)
}

impl B {
    fn absent(&mut self, p: &Parsed, at: u32, name: &str, layer: &str, thing: &str) {
        let d = Diagnostic::new(code("Q07009"))
            .arg("name", name)
            .arg("layer", layer)
            .arg("owner", p.path.clone())
            .arg("thing", thing)
            .arg("file or carry", p.path.clone())
            .arg("where, if known", "no file of this fact set")
            .arg(
                "spelling that works here",
                format!("add the fact file that states the {thing} to the fact list"),
            )
            .span(p.span(at));
        self.diags.push(d);
    }

    fn duplicated(&mut self, p: &Parsed, at: u32, what: &str) {
        let d = Diagnostic::new(code("Q07003"))
            .arg("fact", what)
            .span(p.span(at));
        self.diags.push(d);
    }

    #[allow(clippy::too_many_lines)] // one arm per architecture fact of 16.1b
    fn arch(&mut self, p: &Parsed) -> R<()> {
        if self.have_arch {
            let at = p.forms.first().map_or(0, |a| a.at);
            self.duplicated(p, at, "arch");
            return Ok(());
        }
        self.have_arch = true;
        let mut a = ArchFacts {
            name: Symbol::default(),
            isa: Symbol::default(),
            masking: Masking::Threshold,
            task_level: TaskLevel::Pended,
            atomic_width: 0,
            extent_align: 0,
            entry_return: 0,
            vector_base: None,
            level_bits: 0,
            idle: Vec::new(),
            instructions: Vec::new(),
        };
        let mut seen: Vec<&str> = Vec::new();
        for At { form, at } in &p.forms {
            match form {
                Form::Entry { key, val } => {
                    let ctx = format!("arch entry `{key}`");
                    match key.as_str() {
                        "arch" => a.name = Symbol::new(word(val, &ctx)?),
                        "isa" => a.isa = Symbol::new(word(val, &ctx)?),
                        "masking" => {
                            a.masking = match word(val, &ctx)?.as_str() {
                                "threshold" => Masking::Threshold,
                                "source_set" => Masking::SourceSet,
                                "global" => Masking::Global,
                                w => return unsupported(format!("{ctx}: `{w}`")),
                            }
                        }
                        "task_level" => {
                            a.task_level = match word(val, &ctx)?.as_str() {
                                "pended" => TaskLevel::Pended,
                                "tail" => TaskLevel::Tail,
                                w => return unsupported(format!("{ctx}: `{w}`")),
                            }
                        }
                        "atomic_width" => a.atomic_width = small(val, &ctx)?,
                        "extent_align" => a.extent_align = small(val, &ctx)?,
                        "entry_return" => a.entry_return = int(val, &ctx)?,
                        "vector_base" => a.vector_base = Some(field_ref(val, &ctx)?),
                        "level" => {
                            for it in items(val, &ctx)? {
                                let (k, v) = keyed(it, &ctx)?;
                                match k.as_str() {
                                    "bits" => a.level_bits = small(v, &ctx)?,
                                    "top" => {
                                        if int(v, &ctx)? != 0 {
                                            return unsupported(format!(
                                                "{ctx}: `top` other than 0"
                                            ));
                                        }
                                    }
                                    _ => return unsupported(format!("{ctx}: `{k}`")),
                                }
                            }
                        }
                        "idle" => {
                            for it in items(val, &ctx)? {
                                let (k, v) = keyed(it, &ctx)?;
                                let mode = match word(v, &ctx)?.as_str() {
                                    "wait" => IdleMode::Wait,
                                    "spin" => IdleMode::Spin,
                                    w => return unsupported(format!("{ctx}: `{w}`")),
                                };
                                a.idle.push((Symbol::new(k), mode));
                            }
                        }
                        "instructions" => {
                            for it in items(val, &ctx)? {
                                let (row, v) = keyed(it, &ctx)?;
                                a.instructions.push(instruction(&row, v, &ctx)?);
                            }
                        }
                        // Stated, read by no stage of the slice: accepted as written.
                        "byte_order" | "nesting" | "cycle_counter" | "fn_addr" | "vector_table"
                        | "exception_frame" => {}
                        "vectors" => self.vectors(p, val)?,
                        _ => return unsupported(format!("architecture entry `{key}`")),
                    }
                    if seen.contains(&key.as_str()) {
                        self.duplicated(p, *at, key);
                    }
                    seen.push(key);
                }
                Form::Peripheral {
                    name,
                    block,
                    base,
                    body,
                } => self.peripheral(p, *at, name, block, base, body)?,
                other => {
                    return unsupported(format!("architecture file form `{}`", form_name(other)));
                }
            }
        }
        for need in [
            "isa",
            "masking",
            "task_level",
            "atomic_width",
            "extent_align",
            "entry_return",
            "level",
        ] {
            if !seen.contains(&need) {
                let at = p.forms.first().map_or(0, |f| f.at);
                self.absent(p, at, a.name.as_str(), "architecture", need);
            }
        }
        self.db.arch = a;
        Ok(())
    }

    fn vectors(&mut self, p: &Parsed, val: &V) -> R<()> {
        let ctx = "vectors";
        for it in items(val, ctx)? {
            let source = name(&it.key, ctx)?;
            let Some(body) = &it.val else {
                return unsupported(format!("vectors: `{source}` without a body"));
            };
            let mut vf = VectorFact {
                source: source.clone(),
                word: u32::MAX,
                level: None,
                enable: None,
                pend: None,
            };
            for f in items(body, ctx)? {
                let (k, v) = keyed(f, ctx)?;
                match k.as_str() {
                    "word" => vf.word = small(v, ctx)?,
                    "level" => vf.level = Some(field_ref(v, ctx)?),
                    "enable" => vf.enable = Some(field_ref(v, ctx)?),
                    "pend" => vf.pend = Some(seq_ref(v, ctx)?),
                    _ => return unsupported(format!("vectors entry key `{k}`")),
                }
            }
            if vf.word == u32::MAX {
                self.absent(p, it.at, source.as_str(), "vectors", "word");
                continue;
            }
            if self.db.vectors.iter().any(|x| x.source == source) {
                self.duplicated(p, it.at, source.as_str());
                continue;
            }
            self.db.vectors.push(vf);
        }
        Ok(())
    }

    fn peripheral(
        &mut self,
        p: &Parsed,
        at: u32,
        name: &str,
        block: &str,
        base: &V,
        body: &V,
    ) -> R<()> {
        let ctx = format!("peripheral `{name}`");
        let mut pf = PeripheralFact {
            name: Symbol::new(name),
            block: Symbol::new(block),
            space: Symbol::default(),
            base: int(base, &ctx)?,
            extent: (0, 0),
            time_source: Vec::new(),
            vector: None,
            vectors: Vec::new(),
            pwm: Vec::new(),
            gate: None,
            kernel: None,
            start: None,
        };
        for it in items(body, &ctx)? {
            let (k, v) = keyed(it, &ctx)?;
            match k.as_str() {
                "time_source" => {
                    let V::List(caps) = v else {
                        return unsupported(format!("{ctx}: time_source `{}`", render(v)));
                    };
                    for c in caps {
                        pf.time_source.push(time_cap(c, &ctx)?);
                    }
                }
                "vector" => match v {
                    V::Rec(events) => {
                        for e in events {
                            let (event, source) = keyed(e, &ctx)?;
                            pf.vectors
                                .push((Symbol::new(event), name_of(source, &ctx)?));
                        }
                    }
                    one => pf.vector = Some(name_of(one, &ctx)?),
                },
                "pwm" => {
                    let V::List(caps) = v else {
                        return unsupported(format!("{ctx}: pwm `{}`", render(v)));
                    };
                    for c in caps {
                        pf.pwm.push(pwm_cap(c, &ctx)?);
                    }
                }
                "gate" => pf.gate = Some(field_ref(v, &ctx)?),
                "kernel" => pf.kernel = Some(Symbol::new(word(v, &ctx)?)),
                "start" => {
                    pf.start = Some(match word(v, &ctx)?.as_str() {
                        "software" => WatchdogStart::Software,
                        "option" => WatchdogStart::Option,
                        w => return unsupported(format!("{ctx}: start `{w}`")),
                    });
                }
                _ => return unsupported(format!("peripheral body entry `{k}`")),
            }
        }
        if self.db.peripherals.iter().any(|x| x.name == pf.name) {
            self.duplicated(p, at, name);
        } else {
            self.db.peripherals.push(pf);
        }
        Ok(())
    }

    // frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
    fn block(&mut self, p: &Parsed, block: &Symbol) -> R<()> {
        if self.db.blocks.contains(block) {
            let at = p.forms.first().map_or(0, |f| f.at);
            self.duplicated(p, at, block.as_str());
            return Ok(());
        }
        self.db.blocks.push(block.clone());
        for At { form, at } in p.forms.iter().skip(1) {
            match form {
                Form::Register {
                    name,
                    offset,
                    fields,
                    whole,
                    reset,
                } => {
                    let ctx = format!("register `{block}.{name}`");
                    let mut rf = register(block, name, offset, fields, whole.as_ref(), &ctx)?;
                    if let Some((v, eq_at)) = reset {
                        // A value past the register's width is never truncated (N14-L524).
                        if rf.bits < 64 && *v >> rf.bits != 0 {
                            let d = Diagnostic::new(code("Q07010"))
                                .arg(
                                    "what",
                                    format!(
                                        "{ctx}: the reset value {v:#x} does not fit its {} bits",
                                        rf.bits
                                    ),
                                )
                                .span(p.span(*eq_at));
                            self.diags.push(d);
                        } else {
                            rf.reset = Some(*v);
                        }
                    }
                    if self
                        .db
                        .registers
                        .iter()
                        .any(|r| r.block == *block && r.name == rf.name)
                    {
                        self.duplicated(p, *at, &ctx);
                    } else {
                        self.db.registers.push(rf);
                    }
                }
                Form::Sequence {
                    name,
                    params,
                    clauses,
                    steps,
                } => {
                    let sym = Symbol::new(name.clone());
                    let dup = self
                        .db
                        .sequences
                        .iter()
                        .any(|s| s.block == *block && s.name == sym)
                        || self
                            .db
                            .refused
                            .iter()
                            .any(|r| r.block == *block && r.name == sym);
                    if dup {
                        self.duplicated(p, *at, &format!("sequence `{block}.{name}`"));
                        continue;
                    }
                    let mut rest = Vec::new();
                    let mut settled = None;
                    for c in clauses {
                        match settle(c) {
                            Some(n) if settled.is_none() => settled = Some(n),
                            _ => rest.push(c.clone()),
                        }
                    }
                    match sequence(block, name, params, &rest, steps, settled) {
                        Ok(s) => self.db.sequences.push(s),
                        Err(reason) => self.db.refused.push(RefusedSequence {
                            block: block.clone(),
                            name: sym,
                            reason,
                        }),
                    }
                }
                // `search` lines feed the period search, which no stage of the slice runs.
                Form::Search { .. } => {}
                Form::Entry { key, val } if key == "divide" => self.divide(p, block, val)?,
                Form::Entry { key, val } if key == "timingr" => self.timingr(p, block, val)?,
                Form::Entry { key, val } if key == "dead_time" => self.dead_time(block, val)?,
                Form::Entry { key, val } if key == "generators" => self.generators(block, val)?,
                Form::Entry { key, val } if key == "sample" => self.sample(block, val)?,
                Form::Entry { key, val } if key == "convert" => self.convert(block, val)?,
                Form::Entry { key, val } if key == "results" => self.results(block, val)?,
                Form::Entry { key, .. } => return unsupported(format!("block file entry `{key}`")),
                other => return unsupported(format!("block file form `{}`", form_name(other))),
            }
        }
        Ok(())
    }

    // frob:accept DUP002 because="dead_time, sample and divide each read one keyed fact record with its own fields and diagnostics; a shared reader would be longer than the three bodies"
    /// The `dead_time` record of a block (16.1b).
    fn dead_time(&mut self, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("dead_time of `{block}`");
        let (mut field, mut segments) = (None, Vec::new());
        for it in items(val, &ctx)? {
            let (k, v) = keyed(it, &ctx)?;
            match (k.as_str(), v) {
                ("field", v) => field = Some(register_field(v, &ctx)?),
                ("segments", V::List(l)) => {
                    for s in l {
                        segments.push(segment(s, &ctx)?);
                    }
                }
                _ => return unsupported(format!("{ctx}: `{k}`")),
            }
        }
        match field {
            Some((reg, field)) if !segments.is_empty() => {
                self.db.dead_times.push(DeadTimeFact {
                    block: block.clone(),
                    reg,
                    field,
                    segments,
                });
                Ok(())
            }
            _ => unsupported(format!("{ctx}: no `field` or no `segments`")),
        }
    }

    // frob:accept DUP002 because="generators, convert and part read different keyed records; the loops match in shape, the fields differ"
    /// The `generators` record of a block (16.1b).
    fn generators(&mut self, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("generators of `{block}`");
        for it in items(val, &ctx)? {
            let (event, body) = keyed(it, &ctx)?;
            let (mut flag, mut enable, mut edge) = (None, None, None);
            for f in items(body, &ctx)? {
                let (k, v) = keyed(f, &ctx)?;
                match k.as_str() {
                    "flag" => flag = Some(register_field(v, &ctx)?),
                    "enable" => enable = Some(register_field(v, &ctx)?),
                    "edge" => edge = Some(name_of(v, &ctx)?),
                    _ => return unsupported(format!("{ctx}: `{k}`")),
                }
            }
            let (Some(flag), Some(enable), Some(edge)) = (flag, enable, edge) else {
                return unsupported(format!("{ctx}: `{event}` lacks flag, enable or edge"));
            };
            self.db.generators.push(GeneratorFact {
                block: block.clone(),
                name: Symbol::new(event),
                flag,
                enable,
                edge,
            });
        }
        Ok(())
    }

    /// The `sample` record of a converter block (16.1b, D10).
    fn sample(&mut self, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("sample of `{block}`");
        let (mut field, mut cycles) = (None, Vec::new());
        for it in items(val, &ctx)? {
            let (k, v) = keyed(it, &ctx)?;
            match (k.as_str(), v) {
                ("field", v) => field = Some(register_field(v, &ctx)?),
                ("cycles", V::List(l)) => {
                    for c in l {
                        cycles.push(number(c, &ctx)?);
                    }
                }
                _ => return unsupported(format!("{ctx}: `{k}`")),
            }
        }
        match field {
            Some(field) if !cycles.is_empty() => {
                self.db.samples.push(SampleFact {
                    block: block.clone(),
                    field,
                    cycles,
                    convert: None,
                });
                Ok(())
            }
            _ => unsupported(format!("{ctx}: no `field` or no `cycles`")),
        }
    }

    /// The `results` record of a converter block (16.1b, decision N14-Q290).
    fn results(&mut self, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("results of `{block}`");
        let (mut triggered, mut continuous) = (None, None);
        for it in items(val, &ctx)? {
            let (k, v) = keyed(it, &ctx)?;
            match (k.as_str(), v) {
                ("triggered", V::List(l)) => {
                    let mut regs = Vec::new();
                    for r in l {
                        regs.push(name_of(r, &ctx)?);
                    }
                    triggered = Some(regs);
                }
                ("continuous", v) => continuous = Some(register_field(v, &ctx)?),
                _ => return unsupported(format!("{ctx}: `{k}`")),
            }
        }
        match (triggered, continuous) {
            (Some(triggered), Some(continuous)) if !triggered.is_empty() => {
                self.db.results.push(ResultFact {
                    block: block.clone(),
                    triggered,
                    continuous,
                });
                Ok(())
            }
            _ => unsupported(format!("{ctx}: no `triggered` list or no `continuous`")),
        }
    }

    /// The `convert` record of a converter block: it follows the block's `sample` record.
    fn convert(&mut self, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("convert of `{block}`");
        let mut cycles = None;
        for it in items(val, &ctx)? {
            let (k, v) = keyed(it, &ctx)?;
            match k.as_str() {
                "cycles" => cycles = Some(number(v, &ctx)?),
                _ => return unsupported(format!("{ctx}: `{k}`")),
            }
        }
        let (Some(cycles), Some(s)) = (
            cycles,
            self.db.samples.iter_mut().find(|s| s.block == *block),
        ) else {
            return unsupported(format!(
                "{ctx}: no `cycles`, or no `sample` record before it"
            ));
        };
        s.convert = Some(cycles);
        Ok(())
    }

    /// The `routes` record of the part (16.1b, D10).
    fn routes(&mut self, val: &V) -> R<()> {
        let ctx = "routes";
        for it in items(val, ctx)? {
            let key = render(&it.key);
            let Some((user, input)) = key.split_once('.') else {
                return unsupported(format!("{ctx}: key `{key}`"));
            };
            let Some(body) = &it.val else {
                return unsupported(format!("{ctx}: `{key}` without a value"));
            };
            for g in items(body, ctx)? {
                let source = render(&g.key);
                let Some((generator, event)) = source.split_once('.') else {
                    return unsupported(format!("{ctx}: generator `{source}`"));
                };
                let Some(row) = &g.val else {
                    return unsupported(format!("{ctx}: `{source}` without a value"));
                };
                let mut select = Vec::new();
                for f in items(row, ctx)? {
                    let (k, v) = keyed(f, ctx)?;
                    if k != "select" {
                        return unsupported(format!("{ctx}: `{k}`"));
                    }
                    for s in items(v, ctx)? {
                        let (field, code) = keyed(s, ctx)?;
                        select.push((Symbol::new(field), int(code, ctx)?));
                    }
                }
                self.db.routes.push(RouteFact {
                    user: Symbol::new(user),
                    input: Symbol::new(input),
                    generator: (Symbol::new(generator), Symbol::new(event)),
                    select,
                });
            }
        }
        Ok(())
    }

    /// The `timingr` table of a block (N14-L471 follow-up): one row per (kernel, speed) pair, each
    /// stating the word and the rise, fall and filter settings it was computed for. Every key is
    /// required (an unstated assumption is `Unsupported`, never a default); a repeated pair or name
    /// is `Unsupported`.
    fn timingr(&mut self, p: &Parsed, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("timingr of `{block}`");
        for it in items(val, &ctx)? {
            let (name, body) = keyed(it, &ctx)?;
            let rctx = format!("{ctx} row `{name}`");
            let (mut kernel, mut speed, mut wd) = (None, None, None);
            let (mut rise, mut fall, mut anfoff, mut dnf) = (None, None, None, None);
            for f in items(body, &rctx)? {
                let (k, v) = keyed(f, &rctx)?;
                let dup = match k.as_str() {
                    "kernel" => kernel.replace(qty(v, "Hz", &rctx)?).is_some(),
                    "speed" => speed.replace(qty(v, "Hz", &rctx)?).is_some(),
                    "word" => wd.replace(small::<u32>(v, &rctx)?).is_some(),
                    "rise" => rise.replace(qty(v, "s", &rctx)?).is_some(),
                    "fall" => fall.replace(qty(v, "s", &rctx)?).is_some(),
                    "anfoff" => anfoff.replace(boolean(p, f.val_at, v, &rctx)?).is_some(),
                    "dnf" => dnf.replace(small::<u8>(v, &rctx)?).is_some(),
                    _ => return unsupported(format!("{rctx}: `{k}`")),
                };
                if dup {
                    return unsupported(format!("{rctx}: `{k}` twice"));
                }
            }
            let (Some(kernel_hz), Some(speed_hz), Some(word), Some(rise), Some(fall)) =
                (kernel, speed, wd, rise, fall)
            else {
                return unsupported(format!(
                    "{rctx}: a row states `kernel`, `speed`, `word`, `rise` and `fall`"
                ));
            };
            let (Some(anfoff), Some(dnf)) = (anfoff, dnf) else {
                return unsupported(format!("{rctx}: a row states `anfoff` and `dnf`"));
            };
            if dnf > 15 {
                return unsupported(format!("{rctx}: `dnf` is 0 to 15"));
            }
            if self.db.timings.iter().any(|t| {
                t.block == *block
                    && (t.name.as_str() == name
                        || (t.kernel_hz == kernel_hz && t.speed_hz == speed_hz))
            }) {
                return unsupported(format!(
                    "{rctx}: the name or the (kernel, speed) pair is repeated"
                ));
            }
            self.db.timings.push(TimingFact {
                block: block.clone(),
                name: Symbol::new(name),
                kernel_hz,
                speed_hz,
                word,
                rise,
                fall,
                anfoff,
                dnf,
            });
        }
        Ok(())
    }

    /// The `divide` record of a block (N14-Q254).
    fn divide(&mut self, p: &Parsed, block: &Symbol, val: &V) -> R<()> {
        let ctx = format!("divide of `{block}`");
        for it in items(val, &ctx)? {
            let (param, body) = keyed(it, &ctx)?;
            let (mut field, mut by) = (None, Vec::new());
            for f in items(body, &ctx)? {
                let (k, v) = keyed(f, &ctx)?;
                match (k.as_str(), v) {
                    ("field", V::Dot(r, fld)) => {
                        field = Some((Symbol::new(word(r, &ctx)?), Symbol::new(fld.clone())));
                    }
                    ("by", V::List(l)) => {
                        by = l.iter().map(|x| int(x, &ctx)).collect::<R<_>>()?;
                    }
                    _ => return unsupported(format!("{ctx}: `{k}`")),
                }
            }
            let Some((reg, fld)) = field else {
                return unsupported(format!("{ctx}: no `field`"));
            };
            let width = self
                .db
                .registers
                .iter()
                .find(|r| r.block == *block && r.name == reg)
                .and_then(|r| r.fields.iter().find(|x| x.name == fld))
                .map(|x| x.bits);
            match width {
                Some(w) if u32::from(w) < 64 && by.len() as u64 == 1u64 << w => {}
                Some(_) => {
                    return unsupported(format!(
                        "{ctx}: `by` length is not 2^width of `{reg}.{fld}`"
                    ));
                }
                None => {
                    self.absent(p, it.at, &param, "block", &format!("field {reg}.{fld}"));
                    continue;
                }
            }
            self.db.divides.push(DivideFact {
                block: block.clone(),
                param: Symbol::new(param),
                reg,
                field: fld,
                by,
            });
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines)] // one arm per part fact of 16.1b
    fn part(&mut self, p: &Parsed, index: usize) -> R<()> {
        let first = p.forms.first().map_or(0, |f| f.at);
        if self.have_part.is_some() {
            self.duplicated(p, first, "part facet");
            return Ok(());
        }
        self.have_part = Some((index, first));
        let mut seen: Vec<String> = Vec::new();
        for At { form, at } in &p.forms {
            match form {
                Form::Space { name, body } => {
                    let ctx = format!("addrspace `{name}`");
                    let mut bits = 0u8;
                    let mut rw = false;
                    for it in items(body, &ctx)? {
                        let (k, v) = keyed(it, &ctx)?;
                        match k.as_str() {
                            "pointer" => bits = width(&word(v, &ctx)?, &ctx)?,
                            "access" => rw = word(v, &ctx)? == "rw",
                            "exec" => {
                                boolean(p, it.val_at, v, &ctx)?;
                            }
                            "word" | "latency" => {}
                            _ => return unsupported(format!("addrspace entry `{k}`")),
                        }
                    }
                    if self.spaces.iter().any(|s| s.0.as_str() == name) {
                        self.duplicated(p, *at, name);
                    } else {
                        self.spaces.push((Symbol::new(name.clone()), bits, rw));
                    }
                }
                Form::Region { name, place, body } => {
                    let ctx = format!("region `{name}`");
                    let (space, lo, hi) = slice(place, &ctx)?;
                    let caps = items(body, &ctx)?
                        .iter()
                        .map(|it| {
                            if it.val.is_none() {
                                Ok(Symbol::new(render(&it.key)))
                            } else {
                                unsupported(format!("{ctx}: capability form"))
                            }
                        })
                        .collect::<R<Vec<_>>>()?;
                    let Some(&(ref sp, bits, _)) =
                        self.spaces.iter().find(|s| s.0.as_str() == space)
                    else {
                        self.absent(p, *at, name, "part", &format!("addrspace {space}"));
                        continue;
                    };
                    let rf = RegionFact {
                        name: Symbol::new(name.clone()),
                        space: sp.clone(),
                        space_bits: bits,
                        lo,
                        hi,
                        caps,
                    };
                    if self.db.regions.iter().any(|r| r.name == rf.name) {
                        self.duplicated(p, *at, name);
                    } else {
                        self.db.regions.push(rf);
                    }
                }
                Form::Peripheral {
                    name,
                    block,
                    base,
                    body,
                } => self.peripheral(p, *at, name, block, base, body)?,
                Form::Entry { key, val } => {
                    if seen.contains(key) {
                        self.duplicated(p, *at, key);
                        continue;
                    }
                    seen.push(key.clone());
                    let ctx = format!("part entry `{key}`");
                    match key.as_str() {
                        // N14-Q256: the identities a facet is for; one may be written alone.
                        "part" => {
                            self.db.facet_at = Some(p.span(*at));
                            let list = match val {
                                V::List(l) if !l.is_empty() => l.iter().collect::<Vec<_>>(),
                                V::List(_) => return unsupported(format!("{ctx}: empty list")),
                                one => vec![one],
                            };
                            for v in list {
                                let id = match v {
                                    V::Word(_) | V::Dot(..) => Symbol::new(render(v)),
                                    _ => {
                                        return unsupported(format!(
                                            "{ctx}: identity `{}`",
                                            render(v)
                                        ));
                                    }
                                };
                                if self.db.parts.contains(&id) {
                                    self.duplicated(p, *at, id.as_str());
                                } else {
                                    self.db.parts.push(id);
                                }
                            }
                            self.db.part = self.db.parts.first().cloned().unwrap_or_default();
                        }
                        "priority_bits" => self.priority_bits = Some(small(val, &ctx)?),
                        "mpu_regions" => self.db.mpu_regions = Some(small(val, &ctx)?),
                        "gpio_reset_mode" => {
                            self.db.gpio_reset_mode = Some(Symbol::new(word(val, &ctx)?));
                        }
                        "image" => {
                            for it in items(val, &ctx)? {
                                let (k, v) = keyed(it, &ctx)?;
                                let (region, lo, hi) = slice(v, &ctx)?;
                                self.db.images.push(ImageFact {
                                    name: Symbol::new(k),
                                    region: Symbol::new(region),
                                    lo,
                                    hi,
                                });
                            }
                        }
                        "caches" => {
                            for it in items(val, &ctx)? {
                                let (k, v) = keyed(it, &ctx)?;
                                let mut on = None;
                                for f in items(v, &ctx)? {
                                    let (fk, fv) = keyed(f, &ctx)?;
                                    match fk.as_str() {
                                        "on" => on = Some(seq_ref(fv, &ctx)?),
                                        "speculative_fill" | "can_disable" => {
                                            boolean(p, f.val_at, fv, &ctx)?;
                                        }
                                        "line" => {}
                                        _ => {
                                            return unsupported(format!("caches entry key `{fk}`"));
                                        }
                                    }
                                }
                                match on {
                                    Some(on) => self.db.caches.push(CacheFact {
                                        name: Symbol::new(k),
                                        on,
                                    }),
                                    None => self.absent(p, it.at, &k, "part", "on"),
                                }
                            }
                        }
                        "pins" => {
                            for it in items(val, &ctx)? {
                                let (k, v) = keyed(it, &ctx)?;
                                let (mut port, mut bit) = (None, None);
                                for f in items(v, &ctx)? {
                                    let (fk, fv) = keyed(f, &ctx)?;
                                    match fk.as_str() {
                                        "port" => port = Some(Symbol::new(word(fv, &ctx)?)),
                                        "bit" => bit = Some(small(fv, &ctx)?),
                                        "af" => {
                                            for a in items(fv, &ctx)? {
                                                let Some(n) = &a.val else {
                                                    return unsupported(format!(
                                                        "{ctx}: af without a number"
                                                    ));
                                                };
                                                self.db.pin_afs.push((
                                                    Symbol::new(k.clone()),
                                                    Symbol::new(render(&a.key)),
                                                    small(n, &ctx)?,
                                                ));
                                            }
                                        }
                                        _ => return unsupported(format!("pins entry key `{fk}`")),
                                    }
                                }
                                match (port, bit) {
                                    (Some(port), Some(bit)) => {
                                        self.db.pins.push((Symbol::new(k), port, bit));
                                    }
                                    _ => self.absent(p, it.at, &k, "part", "port and bit"),
                                }
                            }
                        }
                        "vectors" => self.vectors(p, val)?,
                        "routes" => self.routes(val)?,
                        "reset_cause" => self.db.reset_cause = reset_cause(val, &ctx)?,
                        "revision_id" => self.db.revision_id = Some(revision_id(val, &ctx)?),
                        "silicon_rev" => {
                            let V::List(vs) = val else {
                                return unsupported(format!("{ctx}: `silicon_rev` is a list"));
                            };
                            self.db.silicon_rev = vs
                                .iter()
                                .map(|v| Ok(Symbol::new(word(v, &ctx)?)))
                                .collect::<R<Vec<_>>>()?;
                        }
                        "input_settle" => self.db.input_settle = Some(qty(val, "s", &ctx)?),
                        "clock_solved" => {
                            self.db.clock_at = Some(p.span(*at));
                            for it in items(val, &ctx)? {
                                let (k, v) = keyed(it, &ctx)?;
                                self.db.clocks.push(clock(&k, v, &ctx)?);
                            }
                        }
                        "runtime_default" => {
                            self.db.runtime_default = Some(runtime(p, *at, val, &self.db.arch)?);
                        }
                        _ => return unsupported(format!("part entry `{key}`")),
                    }
                }
                other => return unsupported(format!("part file form `{}`", form_name(other))),
            }
        }
        Ok(())
    }

    /// Joins across files: peripheral spaces and extents, level values, reference checks.
    fn finish(mut self, files: &[Parsed]) -> R<FactDb> {
        if !self.have_arch {
            self.absent_any(files, "fact base", "architecture file");
        }
        match self.have_part {
            None => self.absent_any(files, "fact base", "part facet"),
            Some((i, at)) if self.db.parts.is_empty() => {
                if let Some(p) = files.get(i) {
                    self.absent(p, at, "part facet", "part", "part");
                }
            }
            Some(_) => {}
        }
        self.db.level_shift = self
            .priority_bits
            .map(|pb| (u32::from(self.db.arch.level_bits).saturating_sub(pb), pb));
        let mmio = self
            .spaces
            .iter()
            .find(|s| s.2)
            .or_else(|| self.spaces.first())
            .map(|s| s.0.clone());
        for i in 0..self.db.peripherals.len() {
            let pf = &self.db.peripherals[i];
            let regs: Vec<&RegisterFact> = self
                .db
                .registers
                .iter()
                .filter(|r| r.block == pf.block)
                .collect();
            let end = regs
                .iter()
                .map(|r| r.offset + u64::from(r.bits).div_ceil(8))
                .max();
            let (name, block) = (pf.name.clone(), pf.block.clone());
            match (end, &mmio) {
                (Some(end), Some(space)) => {
                    let pf = &mut self.db.peripherals[i];
                    pf.extent = (pf.base, pf.base + end);
                    pf.space = space.clone();
                }
                (None, _) => self.absent_any(files, name.as_str(), &format!("block file {block}")),
                (_, None) => self.absent_any(files, name.as_str(), "addrspace"),
            }
        }
        self.check_refs(files);
        if self.diags.is_empty() {
            Ok(self.db)
        } else {
            Err(FrontFailure::User(self.diags))
        }
    }

    /// `Q07009` for a fact the set as a whole lacks: spanned at the first file, if any.
    fn absent_any(&mut self, files: &[Parsed], name: &str, thing: &str) {
        if let Some(p) = files.first() {
            self.absent(p, 0, name, "fact base", thing);
        } else {
            let d = Diagnostic::new(code("Q07009"))
                .arg("name", name)
                .arg("layer", "fact base")
                .arg("owner", "fact list")
                .arg("thing", thing)
                .arg("file or carry", "no file")
                .arg("where, if known", "no file of this fact set")
                .arg(
                    "spelling that works here",
                    format!("add the fact file that states the {thing} to the fact list"),
                );
            self.diags.push(d);
        }
    }

    fn check_refs(&mut self, files: &[Parsed]) {
        let mut fields: Vec<(String, FieldRef)> = Vec::new();
        let mut seqs: Vec<(String, SeqRef)> = Vec::new();
        if let Some(f) = &self.db.arch.vector_base {
            fields.push(("vector_base".into(), f.clone()));
        }
        for v in &self.db.vectors {
            let s = v.source.to_string();
            fields.extend(
                v.level
                    .iter()
                    .chain(v.enable.iter())
                    .map(|f| (s.clone(), f.clone())),
            );
            seqs.extend(v.pend.iter().map(|q| (s.clone(), q.clone())));
        }
        for pf in &self.db.peripherals {
            fields.extend(pf.gate.iter().map(|f| (pf.name.to_string(), f.clone())));
        }
        for c in &self.db.caches {
            seqs.push((c.name.to_string(), c.on.clone()));
        }
        for c in &self.db.clocks {
            seqs.extend(c.apply.iter().map(|q| (c.name.to_string(), q.clone())));
        }
        if let Some(rc) = &self.db.reset_cause {
            fields.push(("reset_cause".into(), rc.read.clone()));
            fields.extend(
                rc.clear
                    .iter()
                    .map(|f| ("reset_cause".to_owned(), f.clone())),
            );
            for (flag, _) in &rc.map {
                let mut f = rc.read.clone();
                f.field = Some(flag.clone());
                fields.push(("reset_cause".into(), f));
            }
        }
        if let Some(RevisionId::Readable { read, .. }) = &self.db.revision_id {
            fields.push(("revision_id".into(), read.clone()));
        }
        for (owner, f) in fields {
            if !self.db.resolves_field(&f) {
                let what = format!(
                    "{}.{}{}",
                    f.peripheral,
                    f.reg,
                    f.field.as_ref().map_or(String::new(), |x| format!(".{x}"))
                );
                self.absent_any(files, &owner, &what);
            }
        }
        for (owner, s) in seqs {
            let block = self
                .db
                .peripherals
                .iter()
                .find(|p| p.name == s.peripheral)
                .map(|p| p.block.clone());
            let ok = block.is_some_and(|b| {
                self.db
                    .sequences
                    .iter()
                    .any(|q| q.block == b && q.name == s.sequence)
                    || self
                        .db
                        .refused
                        .iter()
                        .any(|q| q.block == b && q.name == s.sequence)
            });
            if !ok {
                self.absent_any(
                    files,
                    &owner,
                    &format!("sequence {}.{}", s.peripheral, s.sequence),
                );
            }
        }
    }
}

fn form_name(f: &Form) -> &'static str {
    match f {
        Form::Entry { .. } => "entry",
        Form::Space { .. } => "addrspace",
        Form::Region { .. } => "region",
        Form::Peripheral { .. } => "peripheral",
        Form::Register { .. } => "register",
        Form::Sequence { .. } => "sequence",
        Form::Search { .. } => "search",
    }
}

fn name_of(v: &V, ctx: &str) -> R<Symbol> {
    name(v, ctx)
}

fn time_cap(c: &V, ctx: &str) -> R<TimeCap> {
    match c {
        V::Word(w) if w == "period_irq" => Ok(TimeCap::PeriodIrq),
        V::Call(f, args) => match (&**f, args.as_slice()) {
            (V::Word(w), [(Some(n), v)]) if w == "counter" && n == "width" => {
                Ok(TimeCap::Counter {
                    width: small(v, ctx)?,
                })
            }
            (V::Word(w), [(None, v)]) if w == "compare" => Ok(TimeCap::Compare {
                channels: small(v, ctx)?,
            }),
            _ => unsupported(format!("{ctx}: time_source `{}`", render(c))),
        },
        _ => unsupported(format!("{ctx}: time_source `{}`", render(c))),
    }
}

fn register(
    block: &Symbol,
    name: &str,
    offset: &V,
    fields: &[FieldDecl],
    whole: Option<&FieldDecl>,
    ctx: &str,
) -> R<RegisterFact> {
    let offset = int(offset, ctx)?;
    if let Some(w) = whole {
        let acc = w.access.as_deref().map_or_else(
            || unsupported(format!("{ctx}: no access word")),
            |a| access(a, ctx),
        )?;
        return Ok(RegisterFact {
            block: block.clone(),
            name: Symbol::new(name),
            offset,
            bits: width(&w.ty, ctx)?,
            access: Some(acc),
            fields: Vec::new(),
            reset: None,
        });
    }
    let mut lo: u32 = 0;
    let mut out = Vec::new();
    for f in fields {
        let bits = width(&f.ty, ctx)?;
        if f.name != "_" {
            let acc = f.access.as_deref().map_or_else(
                || unsupported(format!("{ctx}: field `{}` without access", f.name)),
                |a| access(a, ctx),
            )?;
            let lo8 = u8::try_from(lo)
                .map_or_else(|_| unsupported(format!("{ctx}: field past bit 255")), Ok)?;
            out.push(FieldFact {
                name: Symbol::new(f.name.clone()),
                lo: lo8,
                bits,
                access: acc,
            });
        }
        lo += u32::from(bits);
    }
    let bits =
        u8::try_from(lo).map_or_else(|_| unsupported(format!("{ctx}: wider than 255 bits")), Ok)?;
    Ok(RegisterFact {
        block: block.clone(),
        name: Symbol::new(name),
        offset,
        bits,
        access: None,
        fields: out,
        reset: None,
    })
}

/// `<REGISTER>.<FIELD>` of the block.
fn register_field(v: &V, ctx: &str) -> R<(Symbol, Symbol)> {
    match v {
        V::Dot(r, f) => Ok((Symbol::new(word(r, ctx)?), Symbol::new(f.clone()))),
        _ => unsupported(format!("{ctx}: field `{}`", render(v))),
    }
}

/// `{ codes: lo..=hi, ticks: first by step }`.
fn segment(v: &V, ctx: &str) -> R<DeadSegment> {
    let (mut codes, mut ticks) = (None, None);
    for it in items(v, ctx)? {
        let (k, v) = keyed(it, ctx)?;
        match (k.as_str(), v) {
            ("codes", v) => codes = Some(lo_hi(v, ctx)?),
            ("ticks", V::By(first, step)) => ticks = Some((int(first, ctx)?, int(step, ctx)?)),
            _ => return unsupported(format!("{ctx}: segment `{k}`")),
        }
    }
    match (codes, ticks) {
        (Some((lo, end)), Some((first, step))) if end > lo => Ok(DeadSegment {
            code_lo: lo,
            code_hi: end - 1,
            first,
            step,
        }),
        _ => unsupported(format!("{ctx}: segment without `codes` and `ticks`")),
    }
}

/// One entry of a timer's `pwm:` list.
fn pwm_cap(v: &V, ctx: &str) -> R<PwmCap> {
    match v {
        V::Word(w) if w == "center" => Ok(PwmCap::Center),
        V::Word(w) if w == "break" => Ok(PwmCap::Break),
        V::Call(f, args) => match (&**f, args.as_slice()) {
            (V::Word(w), [(None, n)]) if w == "channels" => Ok(PwmCap::Channels(small(n, ctx)?)),
            (V::Word(w), [(None, n)]) if w == "complementary" => {
                Ok(PwmCap::Complementary(small(n, ctx)?))
            }
            (V::Word(w), [(Some(k), n)]) if w == "repeat" && k == "width" => Ok(PwmCap::Repeat {
                width: small(n, ctx)?,
            }),
            _ => unsupported(format!("{ctx}: pwm `{}`", render(v))),
        },
        _ => unsupported(format!("{ctx}: pwm `{}`", render(v))),
    }
}

/// A sequence in the step subset, or why it is not.
fn sequence(
    block: &Symbol,
    name: &str,
    params: &[String],
    clauses: &[V],
    steps: &[Step],
    settle: Option<u64>,
) -> Result<SequenceFact, String> {
    if let Some(c) = clauses.first() {
        return Err(format!("clause `{}`", render(c)));
    }
    let mut out = Vec::new();
    for s in steps {
        out.push(match s {
            // `field = v;` through a field parameter (`enable(r, field)`).
            Step::Write(E::Path(path), v)
                if path.len() == 1 && param(&path[0], params).is_some_and(|i| i > 0) =>
            {
                SeqStep::WriteParam {
                    param: param(&path[0], params).unwrap_or_default(),
                    value: value(v, params)?,
                }
            }
            Step::Write(t, v) => SeqStep::Write {
                target: target(t, params)?,
                value: value(v, params)?,
            },
            Step::Await(t, v, d) => {
                let Some((within_s, "s")) = quantity(d) else {
                    return Err(format!("await bound `{d}`"));
                };
                SeqStep::Await {
                    target: target(t, params)?,
                    equals: value(v, params)?,
                    within_s,
                }
            }
        });
    }
    Ok(SequenceFact {
        block: block.clone(),
        name: Symbol::new(name),
        params: params.iter().map(|p| Symbol::new(p.clone())).collect(),
        steps: out,
        settle,
    })
}

/// `settle(n, clock: sysclk)` (N14-Q253): the cycle count.
fn settle(c: &V) -> Option<u64> {
    let V::Call(f, args) = c else { return None };
    match (&**f, args.as_slice()) {
        (V::Word(w), [(None, n), (Some(k), V::Word(clk))])
            if w == "settle" && k == "clock" && clk == "sysclk" =>
        {
            int(n, "settle").ok()
        }
        _ => None,
    }
}

fn param(p: &str, params: &[String]) -> Option<u32> {
    params
        .iter()
        .position(|x| x == p)
        .and_then(|i| u32::try_from(i).ok())
}

fn target(e: &E, params: &[String]) -> Result<SeqTarget, String> {
    if let E::Path(path) = e {
        if let Some(pi) = param(&path[0], params) {
            match path.as_slice() {
                [_, reg] => {
                    return Ok(SeqTarget {
                        param: pi,
                        reg: Symbol::new(reg.clone()),
                        field: None,
                    });
                }
                [_, reg, field] => {
                    return Ok(SeqTarget {
                        param: pi,
                        reg: Symbol::new(reg.clone()),
                        field: Some(Symbol::new(field.clone())),
                    });
                }
                _ => {}
            }
        }
        return Err(format!("step target `{}`", path.join(".")));
    }
    Err("step target expression".to_owned())
}

fn value(e: &E, params: &[String]) -> Result<SeqValue, String> {
    match e {
        E::Int(i) => Ok(SeqValue::Int(*i)),
        E::Bool(b) => Ok(SeqValue::Bool(*b)),
        E::Path(p) if p.len() == 1 => param(&p[0], params)
            .map(SeqValue::Param)
            .ok_or_else(|| format!("step value `{}`", p[0])),
        E::Path(_) => target(e, params)
            .map(SeqValue::Read)
            .map_err(|_| format!("register read `{}`", render_e(e))),
        E::Bin(op, a, b) => {
            let (a, b) = (Box::new(value(a, params)?), Box::new(value(b, params)?));
            match op.as_str() {
                "<<" => Ok(SeqValue::Shl(a, b)),
                "+" => Ok(SeqValue::Add(a, b)),
                "*" => Ok(SeqValue::Mul(a, b)),
                "&" => Ok(SeqValue::And(a, b)),
                "|" => Ok(SeqValue::Or(a, b)),
                _ => Err(format!("step operator `{op}`")),
            }
        }
        E::Un(op, a) if op == "~" => Ok(SeqValue::Not(Box::new(value(a, params)?))),
        E::Un(op, _) => Err(format!("step operator `{op}`")),
    }
}

fn render_e(e: &E) -> String {
    match e {
        E::Path(p) => p.join("."),
        _ => "expression".to_owned(),
    }
}

// frob:accept DUP002 because="revision_id walks its keyed rows like reset_cause and clock; the match arms differ per fact, so a shared walker would take a closure per arm and not shorten them"
fn revision_id(val: &V, ctx: &str) -> R<RevisionId> {
    if let V::Call(name, args) = val
        && matches!(&**name, V::Word(w) if w == "unreadable")
    {
        for (k, v) in args {
            if k.as_deref() == Some("source")
                && let V::Str(s) = v
            {
                return Ok(RevisionId::Unreadable(s.clone()));
            }
        }
        return unsupported(format!("{ctx}: `unreadable` without `source`"));
    }
    let (mut read, mut field, mut map) = (None, None, Vec::new());
    for it in items(val, ctx)? {
        let (k, v) = keyed(it, ctx)?;
        match k.as_str() {
            "register" => read = Some(field_ref(v, ctx)?),
            "field" => field = Some(Symbol::new(word(v, ctx)?)),
            "map" => {
                for m in items(v, ctx)? {
                    let (V::Int(code), Some(var)) = (&m.key, &m.val) else {
                        return unsupported(format!("{ctx}: revision map row"));
                    };
                    map.push((*code, Symbol::new(word(var, ctx)?)));
                }
            }
            _ => return unsupported(format!("revision_id key `{k}`")),
        }
    }
    match (read, field) {
        (Some(mut read), Some(f)) if read.field.is_none() => {
            read.field = Some(f);
            Ok(RevisionId::Readable { read, map })
        }
        _ => unsupported(format!("{ctx}: `revision_id` needs `register` and `field`")),
    }
}

fn reset_cause(val: &V, ctx: &str) -> R<Option<ResetCauseFact>> {
    if matches!(val, V::Word(w) if w == "none") {
        return Ok(None);
    }
    let (mut read, mut clear, mut map) = (None, None, Vec::new());
    for it in items(val, ctx)? {
        let (k, v) = keyed(it, ctx)?;
        match k.as_str() {
            "read" => read = Some(field_ref(v, ctx)?),
            "clear" => clear = Some(field_ref(v, ctx)?),
            "map" => {
                for m in items(v, ctx)? {
                    let (flag, var) = keyed(m, ctx)?;
                    map.push((Symbol::new(flag), Symbol::new(word(var, ctx)?)));
                }
            }
            _ => return unsupported(format!("reset_cause key `{k}`")),
        }
    }
    match read {
        Some(read) => Ok(Some(ResetCauseFact { read, clear, map })),
        None => unsupported(format!("{ctx}: no `read`")),
    }
}

/// A `clock_solved` entry with its whole `apply` list (N14-Q253: a list, or one sequence alone).
fn clock(name: &str, v: &V, ctx: &str) -> R<ClockPlan> {
    let (mut sysclk, mut apply, mut clocks) = (None, None, Vec::new());
    for it in items(v, ctx)? {
        let (k, v) = keyed(it, ctx)?;
        match k.as_str() {
            "sysclk" => sysclk = Some(qty(v, "Hz", ctx)?),
            "apply" => {
                apply = Some(match v {
                    V::List(l) if !l.is_empty() => {
                        l.iter().map(|x| seq_ref(x, ctx)).collect::<R<Vec<_>>>()?
                    }
                    _ => vec![seq_ref(v, ctx)?],
                });
            }
            _ => {
                let (lo, hi) = if let V::Range(a, b, true) = v {
                    (qty(a, "Hz", ctx)?, qty(b, "Hz", ctx)?)
                } else {
                    let x = qty(v, "Hz", ctx)?;
                    (x.clone(), x)
                };
                clocks.push(KernelClock {
                    name: Symbol::new(k),
                    lo_hz: lo,
                    hi_hz: hi,
                });
            }
        }
    }
    match (sysclk, apply) {
        (Some(sysclk_hz), Some(apply)) => Ok(ClockPlan {
            name: Symbol::new(name),
            sysclk_hz,
            apply,
            clocks,
        }),
        _ => unsupported(format!("{ctx}: `{name}` without sysclk or apply")),
    }
}

#[allow(clippy::too_many_lines)] // one arm per `runtime` key of 20.4
fn runtime(p: &Parsed, at: u32, val: &V, arch: &ArchFacts) -> R<Runtime> {
    let ctx = "runtime_default";
    let mut rt = Runtime {
        tick: None,
        dispatch: Vec::new(),
        budget_timer: None,
        stack: None,
        frames: None,
        init: Vec::new(),
        vectors: None,
        cache: None,
        idle: None,
        fpu: None,
        panic: None,
        timing: None,
        span: p.span(at),
    };
    for it in items(val, ctx)? {
        let (k, v) = keyed(it, ctx)?;
        let bad = || unsupported(format!("runtime_default `{k}`: `{}`", render(v)));
        match k.as_str() {
            "tick" => match v {
                V::Call(f, args) if matches!(&**f, V::Word(w) if w == "periodic") => {
                    match args.as_slice() {
                        [(None, t), (Some(n), hz)] if n == "at" => {
                            rt.tick = Some(crate::types::Tick {
                                timer: Symbol::new(word(t, ctx)?),
                                hz: qty(hz, "Hz", ctx)?,
                            });
                        }
                        _ => return bad(),
                    }
                }
                _ => return bad(),
            },
            "dispatch" => {
                let V::List(l) = v else { return bad() };
                rt.dispatch = l.iter().map(|x| name(x, ctx)).collect::<R<_>>()?;
            }
            "budget_timer" => rt.budget_timer = Some(Symbol::new(word(v, ctx)?)),
            "stack" => {
                let (r, lo, hi) = slice(v, ctx)?;
                rt.stack = Some((Symbol::new(r), lo, hi));
            }
            "frames" => match v {
                V::Dot(b, m) if m == "static" => rt.frames = Some(Symbol::new(word(b, ctx)?)),
                _ => return bad(),
            },
            "init" => {
                let V::List(l) = v else { return bad() };
                for step in l {
                    let V::Call(f, args) = step else { return bad() };
                    match (&**f, args.as_slice()) {
                        (V::Word(w), [(None, V::Lead(kind))]) if w == "zero" => {
                            rt.init.push(Init::Zero {
                                kind: Symbol::new(kind.clone()),
                            });
                        }
                        (V::Word(w), [(None, V::Lead(kind)), (Some(n), from)])
                            if w == "copy" && n == "from" =>
                        {
                            rt.init.push(Init::Copy {
                                kind: Symbol::new(kind.clone()),
                                from: Symbol::new(word(from, ctx)?),
                            });
                        }
                        _ => return bad(),
                    }
                }
            }
            "vectors" => match v {
                V::Dot(b, slot) if matches!(&**b, V::Word(w) if w == "image") => {
                    rt.vectors = Some(Symbol::new(slot.clone()));
                }
                _ => return bad(),
            },
            "cache" => {
                rt.cache = Some(match v {
                    V::Word(w) if w == "none" => Vec::new(),
                    V::List(l) => l
                        .iter()
                        .map(|x| word(x, ctx).map(Symbol::new))
                        .collect::<R<_>>()?,
                    _ => return bad(),
                });
            }
            "idle" => {
                let w = word(v, ctx)?;
                match arch.idle.iter().find(|(n, _)| n.as_str() == w) {
                    Some((_, m)) => rt.idle = Some(*m),
                    None => return bad(),
                }
            }
            "fpu" => match v {
                V::Call(f, args)
                    if matches!(&**f, V::Word(w) if w == "save_in_isr")
                        && args.len() == 1
                        && args[0].0.is_none() =>
                {
                    rt.fpu = Some(Fpu {
                        save_in_isr: boolean(p, at, &args[0].1, ctx)?,
                    });
                }
                _ => return bad(),
            },
            "panic" => {
                rt.panic = Some(match v {
                    V::Call(f, args)
                        if matches!(&**f, V::Word(w) if w == "reset_after")
                            && matches!(args.as_slice(), [(None, V::Word(b))] if b == "blackbox") =>
                    {
                        Panic::ResetAfterBlackbox
                    }
                    V::Word(w) if w == "reset_system" => Panic::ResetSystem,
                    V::Word(w) if w == "halt" => Panic::Halt,
                    _ => return bad(),
                });
            }
            "timing" => match v {
                V::Word(w) if w == "measured" => rt.timing = Some(Timing::Measured),
                _ => return bad(),
            },
            _ => return unsupported(format!("runtime_default entry `{k}`")),
        }
    }
    Ok(rt)
}
