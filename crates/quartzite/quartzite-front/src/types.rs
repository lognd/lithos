//! The frozen types of IC-QZ that `quartzite-front` owns (lithos 14.4; decision N14-L412).
//! No later package edits this file: a change is an IC bump on its own ticket.
//!
//! Order of every `Vec`: source order, or the order a fact file or carry states. Never the
//! spelling of a name (CANON K80 clause 9).

use regolith_diag::{Diagnostic, Span, Symbol};
use regolith_num::Exact;
use regolith_tir::Tir;

/// One input file, passed as bytes. `path` is workspace-relative, as a span prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct File<'a> {
    /// The path a diagnostic prints.
    pub path: &'a str,
    /// The bytes.
    pub bytes: &'a [u8],
}

/// A tool defect of stages 0 to 2 (exit class 3); never a user diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontDefect {
    /// A fact form, a carry field or an input count outside the slice subset, by name.
    Unsupported(String),
    /// A construct of a program source outside the slice subset, at its place (decision
    /// N14-L417).
    UnsupportedAt(Refusal),
    /// A broken invariant of the front end.
    Internal(String),
}

/// A construct of a program source that this toolchain does not read (decision N14-L417).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The form, as the source writes its first token (`#![`, `const`, `u8`).
    pub form: String,
    /// Where it is: file, line and column of its first byte.
    pub span: Span,
    /// What is not supported, in plain words, with what the toolchain reads instead.
    pub what: String,
}

impl std::fmt::Display for Refusal {
    /// `<file>:<line>:<col>: not supported by this toolchain: <what>`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}:{}:{}: not supported by this toolchain: {}",
            self.span.file, self.span.line, self.span.col, self.what
        )
    }
}

impl std::fmt::Display for FrontDefect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrontDefect::Unsupported(s) => write!(f, "not supported by this toolchain: {s}"),
            FrontDefect::UnsupportedAt(r) => r.fmt(f),
            FrontDefect::Internal(s) => write!(f, "internal error of the front end: {s}"),
        }
    }
}

// frob:accept DUP002 because="an enum of failure variants; it matches other records only in shape; drop when frob ~ZQQAAW6 ships"
/// Why stages 0 to 2 stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontFailure {
    /// Registered codes only.
    User(Vec<Diagnostic>),
    /// A tool defect.
    Defect(FrontDefect),
}

// ---- facts (16.1b) ----

/// `masking:` of the architecture (21.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Masking {
    /// A priority threshold register.
    Threshold,
    /// One enable bit per source.
    SourceSet,
    /// One global enable.
    Global,
}

/// `task_level:` of the architecture (20.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskLevel {
    /// A task level is a software-pended vector.
    Pended,
    /// A task level is the tail of the releasing handler.
    Tail,
}

/// `<peripheral>.<REGISTER>[.<FIELD>]` as a fact file writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRef {
    /// The peripheral instance.
    pub peripheral: Symbol,
    /// The register of its block.
    pub reg: Symbol,
    /// The field; `None` names the whole register.
    pub field: Option<Symbol>,
}

// frob:accept DUP002 because="SeqRef is a plain reference record; the match spans its fields and the next declaration; drop when frob ~ZQQAAW6 ships"
/// `<peripheral>.<sequence>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqRef {
    /// The peripheral instance, the sequence's first argument.
    pub peripheral: Symbol,
    /// The sequence of its block.
    pub sequence: Symbol,
}

/// The architecture file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchFacts {
    /// `arch:`.
    pub name: Symbol,
    /// `isa:`, the `arch` of `Obj@1` and of the region table.
    pub isa: Symbol,
    /// `masking:`.
    pub masking: Masking,
    /// `task_level:`.
    pub task_level: TaskLevel,
    /// `atomic_width:` in bits.
    pub atomic_width: u8,
    /// `extent_align:` in bytes (LK8).
    pub extent_align: u8,
    /// `entry_return:` (29.5.1 LI9).
    pub entry_return: u64,
    /// `vector_base:`; `None` for a fixed table.
    pub vector_base: Option<FieldRef>,
    /// `level.bits`: the width of a level register field.
    pub level_bits: u8,
    /// `idle { .. }`: each admitted `idle:` word with the startup idle it gives.
    pub idle: Vec<(Symbol, IdleMode)>,
    /// `instructions { .. }`: the optional instruction rows the core has, each with its cycle band.
    pub instructions: Vec<InstructionFact>,
}

/// One row of `instructions { .. }` (16.1b): an optional instruction and what it costs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionFact {
    /// The row name (`muls`, `sdiv`, `udiv`), a row of the target's instruction table.
    pub row: Symbol,
    /// Least cycles.
    pub cycles_lo: u32,
    /// Greatest cycles; a worst-case bound takes this end.
    pub cycles_hi: u32,
}

// frob:accept DUP002 because="RegionFact is a fact table row; the match spans its closing fields and the next type; drop when frob ~ZQQAAW6 ships"
/// A `region` row (24.1a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionFact {
    /// The name.
    pub name: Symbol,
    /// Its address space.
    pub space: Symbol,
    /// The bits of that space's pointer.
    pub space_bits: u8,
    /// First address.
    pub lo: u64,
    /// One past the last address.
    pub hi: u64,
    /// The capability words of the row, as written (`rw`, `rx`, `cacheable`).
    pub caps: Vec<Symbol>,
}

/// An `image { <slot>: <region>[lo..hi] }` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFact {
    /// The slot name.
    pub name: Symbol,
    /// The region it lies in.
    pub region: Symbol,
    /// First address.
    pub lo: u64,
    /// One past the last address.
    pub hi: u64,
}

/// One row of a `vectors` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorFact {
    /// The source name.
    pub source: Symbol,
    /// The index of its slot in the `vectors` item; word 0 is the stack pointer word.
    pub word: u32,
    /// The field that holds its level; `None` is a fixed level.
    pub level: Option<FieldRef>,
    /// The field that unmasks it; `None` is never masked by source.
    pub enable: Option<FieldRef>,
    /// The sequence that pends it; `None` is not pendable by software.
    pub pend: Option<SeqRef>,
}

/// A capability of a `time_source:` list (20.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCap {
    /// `counter(width: n)`.
    Counter {
        /// The width in bits.
        width: u8,
    },
    /// `period_irq`.
    PeriodIrq,
    /// `compare(k)`.
    Compare {
        /// The channel count.
        channels: u8,
    },
}

/// `start:` of a watchdog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogStart {
    /// Software starts it.
    Software,
    /// Option bytes can start it: it may be running at S1.
    Option,
}

/// A `peripheral` row with its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeripheralFact {
    /// The instance name.
    pub name: Symbol,
    /// The block type.
    pub block: Symbol,
    /// The address space of `base`.
    pub space: Symbol,
    /// The base address.
    pub base: u64,
    /// The MMIO extent `[lo, hi)`: from `base` to the end of the block's last register.
    pub extent: (u64, u64),
    /// `time_source:`; empty when absent.
    pub time_source: Vec<TimeCap>,
    /// `vector:`.
    pub vector: Option<Symbol>,
    /// The record form of `vector:`: each event and its source, in the order written.
    pub vectors: Vec<(Symbol, Symbol)>,
    /// `pwm:`, what the timer can make; empty when absent.
    pub pwm: Vec<PwmCap>,
    /// `gate:`, the clock-enable field.
    pub gate: Option<FieldRef>,
    /// `kernel:`, the name of the clock that feeds its counter.
    pub kernel: Option<Symbol>,
    /// `start:` of a watchdog.
    pub start: Option<WatchdogStart>,
}

// frob:accept DUP002 because="the match spans the end of Access and the head of FieldFact, two unrelated declarations; drop when frob ~ZQQAAW6 ships"
/// A register access word (17.1), slice subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// `rw`.
    Rw,
    /// `ro`.
    Ro,
    /// `wo`.
    Wo,
    /// `w1c`.
    W1c,
    /// `w1s`.
    W1s,
    /// `w0c`.
    W0c,
}

// frob:accept DUP002 because="FieldFact is a register layout row; only its field shape matches other records; drop when frob ~ZQQAAW6 ships"
/// One field of a register layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldFact {
    /// The name; `_` fields are not listed.
    pub name: Symbol,
    /// The bit position of its least significant bit. The first field written is at bit 0.
    pub lo: u8,
    /// Its width in bits.
    pub bits: u8,
    /// Its access word.
    pub access: Access,
}

/// A `register` row of a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterFact {
    /// The block.
    pub block: Symbol,
    /// The name.
    pub name: Symbol,
    /// The offset from the peripheral's base.
    pub offset: u64,
    /// The width in bits.
    pub bits: u8,
    /// The access word of a register with no layout; `None` when `fields` is not empty.
    pub access: Option<Access>,
    /// The fields of a braced layout.
    pub fields: Vec<FieldFact>,
    /// The vendor reset value of the whole register, the `= <value>` of its row (decision
    /// N14-L524); `None` when the row states none: the value is then unknown, never zero.
    pub reset: Option<u64>,
}

/// A value in a sequence step, slice subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqValue {
    /// An integer literal.
    Int(u64),
    /// `true` or `false`.
    Bool(bool),
    /// A parameter of the sequence, by index.
    Param(u32),
    /// `a << b`.
    Shl(Box<SeqValue>, Box<SeqValue>),
    /// `a + b`.
    Add(Box<SeqValue>, Box<SeqValue>),
    /// `a * b` (IC-QZ bump ~QN4FGE8).
    Mul(Box<SeqValue>, Box<SeqValue>),
    /// `a & b`, bitwise (IC-QZ bump ~QN4FGE8).
    And(Box<SeqValue>, Box<SeqValue>),
    /// `a | b`, bitwise (IC-QZ bump ~QN4FGE8).
    Or(Box<SeqValue>, Box<SeqValue>),
    /// `~a`, bitwise (IC-QZ bump ~QN4FGE8).
    Not(Box<SeqValue>),
    /// A read of a register or field through a peripheral parameter, `p.MODER` (IC-QZ bump
    /// ~QN4FGE8).
    Read(SeqTarget),
}

/// `<param>.<REGISTER>[.<FIELD>]` in a sequence step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqTarget {
    /// The index of the peripheral parameter.
    pub param: u32,
    /// The register.
    pub reg: Symbol,
    /// The field; `None` is the whole register.
    pub field: Option<Symbol>,
}

/// One step of a sequence, slice subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqStep {
    /// `target = value;`.
    Write {
        /// What is written.
        target: SeqTarget,
        /// The value.
        value: SeqValue,
    },
    /// `await target == equals within d;`.
    Await {
        /// What is read.
        target: SeqTarget,
        /// The value waited for.
        equals: SeqValue,
        /// `d` in seconds.
        within_s: Exact,
    },
    /// `<param> = value;` where the parameter is a field the caller passes, `enable(r, field)`
    /// (IC-QZ bump ~QN4FGE8).
    WriteParam {
        /// The index of the field parameter.
        param: u32,
        /// The value.
        value: SeqValue,
    },
}

/// A `sequence` of a block (18), slice subset: no clause but `settle`, no `lower` bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceFact {
    /// The block.
    pub block: Symbol,
    /// The name.
    pub name: Symbol,
    /// The parameter names; the first is the peripheral.
    pub params: Vec<Symbol>,
    /// The steps in the order written.
    pub steps: Vec<SeqStep>,
    /// `settle(n, clock: sysclk)`: at least `n` core cycles after the last step (N14-Q253).
    pub settle: Option<u64>,
}

/// One row of a block's `timingr { .. }` table (N14-L471 follow-up): the register word for a
/// (kernel clock, bus speed) pair, with the edge times and filter settings it was computed for.
/// The claim compares the board's stated edge times with these; nothing is solved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimingFact {
    /// The block.
    pub block: Symbol,
    /// The row name, `fm_400k`.
    pub name: Symbol,
    /// The kernel clock the word was computed for, in Hz.
    pub kernel_hz: Exact,
    /// The bus speed the word gives, in Hz.
    pub speed_hz: Exact,
    /// The `TIMINGR` word.
    pub word: u32,
    /// The rise time (30% to 70%) the word assumes, in seconds: the board's must not exceed it.
    pub rise: Exact,
    /// The fall time the word assumes, in seconds: the board's must not exceed it.
    pub fall: Exact,
    /// `ANFOFF`: the analog noise filter is off.
    pub anfoff: bool,
    /// `DNF`: the digital noise filter length, 0 to 15.
    pub dnf: u8,
}

/// A `divide { <param>: { field: <REGISTER>.<FIELD>, by: [..] } }` entry of a block (N14-Q254).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DivideFact {
    /// The block.
    pub block: Symbol,
    /// The sequence parameter whose value selects the divider.
    pub param: Symbol,
    /// The register of the field it is written to.
    pub reg: Symbol,
    /// The field.
    pub field: Symbol,
    /// The divider of each field value, by value (`2^width` entries).
    pub by: Vec<u64>,
}

/// One capability of a timer's `pwm:` list (16.1b, N14-Q288).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PwmCap {
    /// `channels(n)`.
    Channels(u8),
    /// `complementary(n)`: channels 1 to `n` have a complementary output.
    Complementary(u8),
    /// Center-aligned counting.
    Center,
    /// A break input and break state.
    Break,
    /// `repeat(width: n)`: a repetition counter of `n` bits.
    Repeat {
        /// Bits of the counter.
        width: u8,
    },
}

/// A run of a dead-time grid: codes `code_lo..=code_hi` hold `first`, `first + step`, .. ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadSegment {
    /// The first code.
    pub code_lo: u64,
    /// The last code.
    pub code_hi: u64,
    /// The ticks of the first code.
    pub first: u64,
    /// The ticks between two codes.
    pub step: u64,
}

/// The `dead_time` record of a block (16.1b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeadTimeFact {
    /// The block.
    pub block: Symbol,
    /// The register of the field.
    pub reg: Symbol,
    /// The field.
    pub field: Symbol,
    /// The grid, in code order.
    pub segments: Vec<DeadSegment>,
}

/// One row of the part's `routes` record (16.1b, D10): an event generator wired to the input of a
/// user, with the selector code each side takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteFact {
    /// The peripheral that takes the event (`adc1`).
    pub user: Symbol,
    /// The input of the user (`trigger`).
    pub input: Symbol,
    /// The peripheral and event that raise it (`tim1`, `update`).
    pub generator: (Symbol, Symbol),
    /// The selector fields and the code each takes, in the order written.
    pub select: Vec<(Symbol, u64)>,
}

/// The `sample` and `convert` records of a converter block (16.1b, D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleFact {
    /// The block.
    pub block: Symbol,
    /// The register and field that select a sample time.
    pub field: (Symbol, Symbol),
    /// The sample time of each field value, in cycles of the `kernel:` clock.
    pub cycles: Vec<Exact>,
    /// The conversion time in cycles of the same clock; `None` before the `convert` record.
    pub convert: Option<Exact>,
}

/// The `results` record of a converter block (16.1b, decision N14-Q290): where a conversion's counts
/// are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultFact {
    /// The block.
    pub block: Symbol,
    /// The result registers of the injected group a triggered claim runs, in sequence order.
    pub triggered: Vec<Symbol>,
    /// The register and field a free-running claim overwrites.
    pub continuous: (Symbol, Symbol),
}

// frob:accept DUP002 because="GeneratorFact is a fact table row; the match spans its last field and the next type; drop when frob ~ZQQAAW6 ships"
/// One entry of a block's `generators` record (16.1b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratorFact {
    /// The block.
    pub block: Symbol,
    /// The event name (`update`, `break`).
    pub name: Symbol,
    /// The status flag, register and field.
    pub flag: (Symbol, Symbol),
    /// The interrupt enable, register and field.
    pub enable: (Symbol, Symbol),
    /// `rising` or `level`.
    pub edge: Symbol,
}

/// A `caches` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheFact {
    /// The name.
    pub name: Symbol,
    /// `on:`, the sequence that turns it on.
    pub on: SeqRef,
}

/// The `reset_cause { read, clear, map }` record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetCauseFact {
    /// The register S1 reads once.
    pub read: FieldRef,
    /// The field S1 writes to clear the flags.
    pub clear: Option<FieldRef>,
    /// Flag field to variant name, in the order written.
    pub map: Vec<(Symbol, Symbol)>,
}

/// The part's `revision_id` fact (quartzite 16.2, startup identity).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevisionId {
    /// `revision_id { register, field, map }`: the field S1 reads and its codes.
    Readable {
        /// The field holding the revision code.
        read: FieldRef,
        /// Code to silicon revision name, in the order written.
        map: Vec<(u64, Symbol)>,
    },
    /// `revision_id: unreadable(source: "..")`: only the board identity is checked.
    Unreadable(String),
}

/// A kernel clock of a solved tree, as a band in Hz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelClock {
    /// The name a `kernel:` entry uses.
    pub name: Symbol,
    /// The lower end in Hz.
    pub lo_hz: Exact,
    /// The upper end in Hz.
    pub hi_hz: Exact,
}

/// One `clock_solved` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockPlan {
    /// The entry name.
    pub name: Symbol,
    /// `sysclk:` in Hz.
    pub sysclk_hz: Exact,
    /// `apply:`, the S3 sequences in the order written (N14-Q253; one written alone is a list of one).
    pub apply: Vec<SeqRef>,
    /// The other entries, in the order written.
    pub clocks: Vec<KernelClock>,
}

// ---- board (cuprite 7.12) ----

/// The function a board binds a pin to, slice subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinRole {
    /// `as gpio.out`.
    GpioOut,
}

/// The MCU's member of a net, joined with the part's `pins` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinFact {
    /// The net.
    pub net: Symbol,
    /// The pin name on the part, `pa5`.
    pub pin: Symbol,
    /// The GPIO port peripheral.
    pub port: Symbol,
    /// The bit of the port.
    pub bit: u8,
    /// The bound function.
    pub role: PinRole,
    /// `true` unless the member is `active_low`.
    pub active_high: bool,
    /// The pin level of the net's `safe(off: ..)` clause: `Some(true)` is high.
    pub safe_high: Option<bool>,
}

/// The mode of a board `unused <part>: <mode>;` line (16.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnusedMode {
    /// `analog`.
    Analog,
    /// `pull_down`.
    PullDown,
    /// `drive_low`.
    DriveLow,
}

// ---- items ----

// frob:accept DUP002 because="an enum of one policy entry per variant; it matches other enums only in shape; drop when frob ~ZQQAAW6 ships"
/// A policy value, slice subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyValue {
    /// A bare word.
    Word(Symbol),
    /// An integer.
    Int(u64),
    /// `<word> assumed(because: "..", expires: "..")`: one counted waiver.
    Waived {
        /// The word before `assumed`.
        word: Symbol,
        /// `because:`.
        because: String,
        /// `expires:`.
        expires: String,
    },
}

/// One `key: value` of the `policy` record, `std.policy` entries included after the spread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyEntry {
    /// The dotted key.
    pub key: Symbol,
    /// The value.
    pub value: PolicyValue,
    /// `true` when the entry came from `..std.policy` and the program did not override it.
    pub from_std: bool,
}

/// The workspace ceilings of `[policy]` a source `policy` block may not loosen past (lithos
/// 10.2; decisions N14-L356, N14-L438). The keys quartzite 27.5 and the manifest share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ceilings {
    /// `waivers`: at most.
    pub waivers: u64,
    /// `dep_waivers`: at most.
    pub dep_waivers: u64,
    /// `retire_waivers`: at most.
    pub retire_waivers: u64,
    /// `min_serials`: not below.
    pub min_serials: u64,
    /// `retire_age_report` in days: at most.
    pub retire_age_report_days: u64,
    /// The `[bench_scopes]` table of the root manifest (lithos 10.2; decision N14-L504): the only
    /// scopes a `bench(<scope>)` retire level on a `dyn` term may name.
    pub bench_scopes: Vec<(String, BenchScope)>,
}

/// What a declared bench scope is (CANON K10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BenchScope {
    /// A bench on the real article.
    Article,
    /// A fixture; it closes nothing on a plant.
    Rig,
}

/// The resolved policy record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// The entries: std's in the order of 27.5, then the program's in source order.
    pub entries: Vec<PolicyEntry>,
    /// The number of counted waivers in the whole program (27.4).
    pub waivers: u32,
    /// The item.
    pub span: Span,
}

/// `tick: periodic(<timer>, at: <freq>)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tick {
    /// The timer, without the board alias.
    pub timer: Symbol,
    /// `at:` in Hz.
    pub hz: Exact,
}

/// One `init:` step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Init {
    /// `zero(.<kind>)`.
    Zero {
        /// The section kind, `bss`.
        kind: Symbol,
    },
    /// `copy(.<kind>, from: <region>)`.
    Copy {
        /// The section kind, `data`.
        kind: Symbol,
        /// The region of the load image.
        from: Symbol,
    },
}

/// The startup idle an `idle:` word gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleMode {
    /// `wait` and a jump.
    Wait,
    /// The jump alone.
    Spin,
}

/// `fpu: save_in_isr(<bool>)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fpu {
    /// The argument.
    pub save_in_isr: bool,
}

/// `panic:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panic {
    /// `reset_after(blackbox)`.
    ResetAfterBlackbox,
    /// `reset_system`.
    ResetSystem,
    /// `halt`.
    Halt,
}

/// `timing:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timing {
    /// `measured`.
    Measured,
}

// frob:accept DUP002 because="Runtime records the optional clauses of a runtime block; optional fields share no behaviour; drop when frob ~ZQQAAW6 ships"
/// The `runtime` record after the spread. An entry the program did not write is `None` or empty;
/// stage 3 reports `Q34401 runtime_entry_missing` for one it needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runtime {
    /// `tick:`.
    pub tick: Option<Tick>,
    /// `dispatch:`, the pool in the order written; names without the board alias.
    pub dispatch: Vec<Symbol>,
    /// `budget_timer:`.
    pub budget_timer: Option<Symbol>,
    /// `stack:` as region and the offsets `[lo, hi)` inside it.
    pub stack: Option<(Symbol, u64, u64)>,
    /// `frames:`, the region of `<region>.static`.
    pub frames: Option<Symbol>,
    /// `init:`.
    pub init: Vec<Init>,
    /// `vectors:`, the image slot.
    pub vectors: Option<Symbol>,
    /// `cache:`, the caches in the order written; `Some([])` for `cache: none`, `None` when the
    /// entry is not written (N14-Q259; 20.4 requires it on a part with a cache).
    pub cache: Option<Vec<Symbol>>,
    /// `idle:`.
    pub idle: Option<IdleMode>,
    /// `fpu:`.
    pub fpu: Option<Fpu>,
    /// `panic:`.
    pub panic: Option<Panic>,
    /// `timing:`.
    pub timing: Option<Timing>,
    /// The item.
    pub span: Span,
}

impl Runtime {
    /// A record with no entry written, for the item at `span`.
    #[must_use]
    pub fn empty(span: Span) -> Self {
        Self {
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
            span,
        }
    }
}

/// What a top-level `let` binds, slice subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LetValue {
    /// `board.reset_cause`.
    ResetCause,
    /// `board.<tim>.claim(..)`, a PWM timer claim (quartzite 5.1a).
    PwmTimer(PwmTake),
    /// `<timer>.ch(n).pwm(..)`, a channel claim (quartzite 5.1a).
    PwmChannel(PwmChannel),
    /// `std.pwm3(..)` (quartzite 5.1a rule 7).
    Pwm3(Pwm3),
    /// `board.<adc>.claim(..)`, a converter claim (quartzite 5.1a rule 8).
    AdcTake(AdcTake),
    /// `<adc>.ch(n).sense(from: board.<chain>, ..)`, a channel read (quartzite 12.1).
    Sense(SenseTake),
    /// `board.<timer>.count(per_rev: n)`, an encoder count (quartzite 12.1).
    Count(CountTake),
    /// `board.<usart>.claim(..)`, a serial port claim (quartzite 19.1; init only, R2a).
    Usart(UsartTake),
    /// `board.<spi>.claim()`, a spi master claim: the peripheral clock gate (quartzite 19.1; no bus parameter, R2).
    Spi(SpiTake),
    /// `board.<i2c>.claim(speed: ..)`, an I2C master claim (quartzite 19.1; init only).
    I2c(I2cTake),
}

/// A solved I2C master claim: the registers `start_i2c` writes (quartzite 19.1, N14-L471 follow-up).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I2cTake {
    /// The I2C instance.
    pub peripheral: Symbol,
    /// `speed:`, in Hz.
    pub speed_hz: u32,
    /// The kernel clock of the table row, in Hz.
    pub kernel_hz: u32,
    /// The table row the word comes from.
    pub row: Symbol,
    /// The `TIMINGR` word of the row.
    pub timingr: u32,
    /// The rise time the row assumes, in seconds.
    pub rise: Exact,
    /// The fall time the row assumes, in seconds.
    pub fall: Exact,
    /// `ANFOFF` of the row.
    pub anfoff: bool,
    /// `DNF` of the row.
    pub dnf: u8,
}

/// A spi master claim: the peripheral whose clock the claim enables, and with `sck:` and `max:` its
/// bus clocking (quartzite 19.1, 16.1b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiTake {
    /// The SPI instance.
    pub peripheral: Symbol,
    /// The bus clocking of `claim(sck: .., max: ..)`; `None` for the claim with no argument, which
    /// enables the clock gate and nothing else.
    pub bus: Option<SpiBus>,
}

// frob:accept DUP002 because="SpiBus is one record of solved bus numbers; its fields match other records only in shape"
/// The clocking a SPI claim solved: the divisor is the least entry of the block's `divide` table
/// with `kernel / divisor <= sck`, so the bus is never faster than requested (N14-L478 follow-up).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiBus {
    /// `sck:`, the clock asked for, in Hz.
    pub requested: Exact,
    /// `max:`, the part's limit, in Hz; `requested` does not exceed it.
    pub max: Exact,
    /// The divider the claim chose (`kernel / div`).
    pub div: u64,
    /// The value of the divisor field that selects `div`: the index in the `divide` list.
    pub field: u64,
    /// The achieved clock at the fast end of the kernel clock band, in Hz: never above `requested`.
    pub achieved_hi: Exact,
    /// The achieved clock at the slow end of the kernel clock band, in Hz.
    pub achieved_lo: Exact,
    /// The register steps of one `spi_cfg`, the cost of a reconfigure between two transactions.
    pub cfg_steps: usize,
}

/// The parity of a UART frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UartParity {
    /// `n`: no parity bit.
    None,
    /// `e`: even parity.
    Even,
    /// `o`: odd parity.
    Odd,
}

/// A solved serial port claim: the registers an init writes (quartzite 19.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsartTake {
    /// The USART instance.
    pub peripheral: Symbol,
    /// `baud:`, as asked.
    pub baud: u32,
    /// The baud the divisor gives, rounded down to a whole bit per second.
    pub actual_baud: u32,
    /// The baud rate register value, the kernel clock over the baud (16x oversampling).
    pub brr: u32,
    /// Data bits of the frame, parity not counted: 7, 8 or 9.
    pub data_bits: u8,
    /// The parity of the frame.
    pub parity: UartParity,
    /// Stop bits of the frame: 1 or 2.
    pub stop_bits: u8,
    /// `tx_queue:`, the transmit queue length the spec names; the claim allocates none (R4).
    pub tx_queue: u32,
    /// The pin of `tx:`.
    pub tx: Option<PwmPin>,
    /// The pin of `rx:`.
    pub rx: Option<PwmPin>,
}

/// A solved encoder count: the timer, the reload and the two input pins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountTake {
    /// The timer instance.
    pub timer: Symbol,
    /// `per_rev:`, the counts per revolution.
    pub per_rev: u32,
    /// The reload register value, `per_rev - 1`.
    pub reload: u32,
    /// The pins of channels 1 and 2.
    pub pins: [PwmPin; 2],
}

/// A sensor on a converter channel, bound to a sense chain of the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenseTake {
    /// The chain the channel reads, `v_bus`.
    pub chain: Symbol,
    /// The converter instance.
    pub converter: Symbol,
    /// The channel number.
    pub channel: u8,
    /// The MCU pin the chain ends on.
    pub pin: Symbol,
    /// `bandwidth:` in hertz.
    pub bandwidth_hz: Exact,
    /// `alias_margin:` as written, in decibels.
    pub alias_margin_db: Exact,
}

/// A solved ADC claim: how conversions start and the sample time as a field code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdcTake {
    /// The converter instance.
    pub converter: Symbol,
    /// What starts a conversion.
    pub mode: AdcMode,
    /// The value of the sample-time field.
    pub sample_code: u32,
    /// The sample time in seconds.
    pub sample_s: Exact,
    /// Sample plus convert, in seconds.
    pub t_conv_s: Exact,
}

/// What starts the conversions of a claimed converter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdcMode {
    /// `trigger:` a timer event, `offset:` after it.
    Triggered {
        /// The timer and event that start a conversion.
        trigger: (Symbol, Symbol),
        /// `offset:` after the event, in seconds.
        offset_s: Exact,
        /// The selector fields of the route and the code each takes.
        select: Vec<(Symbol, u64)>,
    },
    /// `continuous`: free-running, a read returns the latest conversion.
    Continuous,
}

/// A solved PWM timer claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwmTake {
    /// The timer instance.
    pub timer: Symbol,
    /// `count: .center`.
    pub center: bool,
    /// `repeat:`, 1 when absent.
    pub repeat: u32,
    /// `break:` was written.
    pub brk: bool,
    /// The prescaler register value.
    pub psc: u32,
    /// The reload register value.
    pub arr: u32,
    /// The repetition register value.
    pub rcr: u32,
    /// The solved frequency in Hz.
    pub hz: Exact,
}

/// One pin a channel claim drives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwmPin {
    /// The net of the timer pin.
    pub net: Symbol,
    /// The port peripheral.
    pub port: Symbol,
    /// The bit in the port.
    pub bit: u8,
    /// The alternate function number.
    pub af: u8,
}

/// A solved channel claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwmChannel {
    /// The timer instance.
    pub timer: Symbol,
    /// The channel number, 1 based.
    pub channel: u8,
    /// The pin of `out:`.
    pub out: PwmPin,
    /// The pin of `out_n:`.
    pub out_n: Option<PwmPin>,
    /// The dead-time field code and its length in kernel clock ticks.
    pub dead: Option<(u32, u32)>,
    /// The dead time in seconds.
    pub dead_time: Option<Exact>,
    /// The bridge whose gates are on the channel's nets, `board.<bridge>.t_dead_ctl`.
    pub bridge: Option<Symbol>,
    /// The compare value held at the end of startup.
    pub compare: u32,
    /// The names the program wrote after `out:` and `out_n:`.
    pub named: Vec<Symbol>,
}

// frob:accept DUP002 because="Pwm3 is a declared item record; only its closing fields match other declarations; drop when frob ~ZQQAAW6 ships"
/// `std.pwm3(..)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pwm3 {
    /// The `let` names of the three channel handles.
    pub channels: [Symbol; 3],
    /// `max:`, a ratio.
    pub max: Exact,
}

/// A top-level `let`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Let {
    /// The name.
    pub name: Symbol,
    /// The value.
    pub value: LetValue,
    /// The item.
    pub span: Span,
}

/// A parameter type, slice subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamTy {
    /// `Pin[Output]` or `Pin<PA5>[Output]`: an output pin.
    Output,
    /// `Pin[Input]` or `Pin<PA5>[Input]`: an input pin (read, never set).
    Input,
    /// `Sensor<Q>`: a linear sensor handle (12.1); the payload is `Q` as written, `auto` for the
    /// inferred spelling (15.5).
    Sensor(Symbol),
    /// `Latest<T>`: the read-only view of a `shared` object of type `?T` (12.5); the payload is `T`.
    Latest(Symbol),
    /// `Saturating<P>`: the clamped port face of a `std.pwm3(..)` or a channel (5.1a); the payload
    /// is `Pwm3` or `Pwm`.
    Saturating(Symbol),
    /// `Pwm`: a single PWM channel handle (5.1a).
    Pwm,
    /// `&ResetCause`: a reference to the cause the startup consumed (16.2).
    ResetCause,
    /// `shared T`: the write access of a task to a `shared` object of the scalar type `T`
    /// (21.1; IC-QZ bump N14-L466, additive); the payload is `T` as written, spaces dropped.
    Shared(Symbol),
}

impl ParamTy {
    /// The type as written in a task head.
    #[must_use]
    pub fn spelling(&self) -> String {
        match self {
            ParamTy::Output => "Pin[Output]".to_owned(),
            ParamTy::Input => "Pin[Input]".to_owned(),
            ParamTy::Sensor(q) => format!("Sensor<{q}>"),
            ParamTy::Latest(t) => format!("Latest<{t}>"),
            ParamTy::Saturating(p) => format!("Saturating<{p}>"),
            ParamTy::Pwm => "Pwm".to_owned(),
            ParamTy::ResetCause => "&ResetCause".to_owned(),
            ParamTy::Shared(t) => format!("shared {t}"),
        }
    }
}

/// A task parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// The name.
    pub name: Symbol,
    /// The type.
    pub ty: ParamTy,
    /// The parameter.
    pub span: Span,
}

/// The mantissa interval and scale of a numeric value: the value is `m * 2^-frac * 10^-dec` for an
/// integer `m` in `lo..=hi` (quartzite 7, 8). An integer type has `frac` 0 and `dec` 0;
/// `fixed<iN, frac: f>` has `frac` `f`; `pct<u16>` (100% = 10000, N14-L491) has `dec` 4. The scale is one
/// exact rational, binary times decimal, and the rules of section 8 apply to it unchanged.
/// IC-QZ bump ~M1VJFXW: `dec` added (additive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Num {
    /// The least mantissa.
    pub lo: i64,
    /// The greatest mantissa.
    pub hi: i64,
    /// The binary scale exponent: the value is the mantissa times `2^-frac` (and `10^-dec`).
    pub frac: u8,
    /// The decimal scale exponent: the value is the mantissa times `10^-dec` (and `2^-frac`).
    pub dec: u8,
}

/// The type of a value in a task body, slice subset: `bool`, an integer or a `fixed` number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    /// `bool`.
    Bool,
    /// An integer or `fixed<iN, frac: f>`.
    Num(Num),
}

/// A `static`: `bool`, an integer or a `fixed<iN, frac: f>` number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// The name.
    pub name: Symbol,
    /// The type.
    pub ty: Ty,
    /// The initial value: 0 or 1 for `bool`, else the mantissa.
    pub init: i64,
    /// The declaration.
    pub span: Span,
}

/// A declared type that is no scalar: a name with type arguments, `PidState<V<fixed<i16, frac: 11>>>`,
/// or a scalar leaf inside one (IC bump: added with the aggregate `static`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclTy {
    /// `bool`, an integer or `fixed<iN, frac: f>`.
    Scalar(Ty),
    /// A quantity `<unit><<repr>>`, `V<fixed<i16, frac: 11>>`: the unit as written and its
    /// representation (lithos 4.3, quartzite 7).
    Quantity {
        /// The unit head, `V`, `A`, `Hz`, `s`.
        unit: Symbol,
        /// The number type that holds it.
        repr: Ty,
    },
    /// `rot2<u16>`: an angle in turns on an unsigned integer.
    Rot {
        /// The integer type.
        repr: Ty,
    },
    /// `int<lo..=hi>`.
    Range {
        /// The least value.
        lo: i64,
        /// The greatest value.
        hi: i64,
    },
    /// `[N]<elem>`.
    Array {
        /// The length.
        len: u32,
        /// The element type.
        elem: Box<DeclTy>,
    },
    /// `<name>` or `<name><<args>>`.
    Named {
        /// The head.
        name: Symbol,
        /// The arguments, in order.
        args: Vec<DeclTy>,
    },
}

/// A `static` of an aggregate type, initialised `.zero` (its lifecycle `init`), as
/// `static st: PidState<V<fixed<i16, frac: 11>>> = .zero;` (IC bump: added with the aggregate `static`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggState {
    /// The name.
    pub name: Symbol,
    /// The type.
    pub ty: DeclTy,
    /// The declaration.
    pub span: Span,
}

// frob:accept DUP002 because="ConstItem is a plain item record with name, type, value and span; it matches other records only in shape; drop when frob ~ZQQAAW6 ships"
/// A top-level `const` (IC bump: additive). Its value is checked against `ty` when `ty` is a
/// quantity or an `int<..>` range; an evaluated value is built, any other stays deferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstItem {
    /// The name.
    pub name: Symbol,
    /// The declared type; `None` for `const <name> = <value>;`.
    pub ty: Option<DeclTy>,
    /// The evaluated value (IC-QZ bump ~GMDEY6P, additive); `None` for a value form the reader
    /// does not evaluate, which stays deferred in [`Items::unbuilt`].
    pub value: Option<ConstVal>,
    /// The item.
    pub span: Span,
}

/// The value of a `const`, evaluated at read time (IC-QZ bump ~GMDEY6P, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstVal {
    /// An integer literal.
    Int(i64),
    /// A quantity: the magnitude in the base unit of a known unit (`24000mV` is 24 `V`), or as
    /// written with the unit expression of a bracketed unit (`0.8[V/A]` is 4/5 `V/A`).
    Quantity {
        /// The magnitude.
        value: Exact,
        /// The base unit, or the bracketed unit expression without its brackets.
        unit: Symbol,
    },
    /// `.<name>`: a variant.
    Variant(Symbol),
    /// `<name>(<args>)`: a constructor call or a std helper; the arguments in order, a named one
    /// carrying its field name.
    Call {
        /// The callee, a dotted path joined by `.`.
        name: Symbol,
        /// The arguments.
        args: Vec<(Option<Symbol>, ConstVal)>,
    },
    /// `lo..=hi` or `lo..`: an interval; `inclusive` for `..=`.
    Range {
        /// The least value.
        lo: Box<ConstVal>,
        /// The greatest value.
        hi: Box<ConstVal>,
        /// `..=`.
        inclusive: bool,
    },
    /// `[a, b, ..]`.
    List(Vec<ConstVal>),
    /// `true` or `false`.
    Bool(bool),
    /// A number of a `fixed<iN, frac: f>` type, exact (IC-QZ bump, N14-L449, additive): `mant` is the
    /// value times `2^frac`, as `(1 / sqrt(3)).to(fixed<i32, frac: 31>, .round)` rounds it once.
    Fixed {
        /// The mantissa, inside the interval of the declared type.
        mant: i64,
        /// The fraction bits of the declared type.
        frac: u8,
    },
}

/// A top-level `shared <name>: <type> = <value>;` (IC bump: additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedItem {
    /// The name.
    pub name: Symbol,
    /// The declared type.
    pub ty: DeclTy,
    /// The evaluated initial value (IC-QZ bump ~8BBB3TS, additive); `None` for a value form the
    /// reader does not evaluate, which stays deferred in [`Items::unbuilt`].
    pub value: Option<ConstVal>,
    /// The item.
    pub span: Span,
}

/// A field of a `layout`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutField {
    /// The name.
    pub name: Symbol,
    /// The type.
    pub ty: DeclTy,
}

/// A top-level `layout <name> { <field>: <type>, .. }` (IC bump: additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutItem {
    /// The name.
    pub name: Symbol,
    /// The fields, in source order.
    pub fields: Vec<LayoutField>,
    /// The item.
    pub span: Span,
}

/// A parameter of a `fn`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnParam {
    /// The name.
    pub name: Symbol,
    /// The type.
    pub ty: DeclTy,
    /// The type as written, when it uses an outcome form (`?T`, `T!E`) or an inferred argument; `ty`
    /// is then the type at the bottom of it (IC bump: additive).
    pub syntax: Option<crate::outcome::TypeSyntax>,
    /// `+/- auto` after the type: the tolerance is the caller's.
    pub tol_auto: bool,
}

/// The signature of a `fn` (IC bump: additive). The body is read by no pass yet (it holds the
/// W6 math); `body` is its span, `None` for a signature that ends in `;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnItem {
    /// The name; a std function is its dotted path.
    pub name: Symbol,
    /// The parameters.
    pub params: Vec<FnParam>,
    /// The return type; `None` for none.
    pub ret: Option<DeclTy>,
    /// The return type as written, when it uses an outcome form (IC bump: additive).
    pub ret_syntax: Option<crate::outcome::TypeSyntax>,
    /// `+/- auto` after the return type.
    pub ret_tol_auto: bool,
    /// The item.
    pub span: Span,
    /// The braces of the body, when written.
    pub body: Option<Span>,
    /// The typed body (D16 to D21, N14-L448): `None` for a body outside the numeric subset.
    pub typed: Option<FnSummary>,
}

/// An exact ratio `num / den`, `den > 0`, lowest terms (a body bound or scale).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    /// The numerator.
    pub num: i128,
    /// The denominator.
    pub den: i128,
}

/// A site of a typed body: a two-word value or a live `.sat` (D18, D19).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodySite {
    /// Where the expression is.
    pub at: Span,
    /// The expression, as written.
    pub text: String,
    /// The mantissa interval, low end.
    pub lo: i128,
    /// The mantissa interval, high end.
    pub hi: i128,
    /// The signed bit width the interval needs.
    pub bits: u32,
}

/// The bound of a `+/- auto` result (D20): `c0 + sum c_p * e_p`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyBound {
    /// The constant term, `u0 + F`.
    pub c0: Ratio,
    /// One coefficient per `+/- auto` parameter, in parameter order.
    pub coefs: Vec<(Symbol, Ratio)>,
}

/// One stored result of a typed body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyField {
    /// The field (`d`, `q`, `a`..), empty for a plain result.
    pub name: String,
    /// The stored mantissa interval, low end.
    pub lo: i128,
    /// The stored mantissa interval, high end.
    pub hi: i128,
    /// The scale of the stored mantissa, in the coherent unit.
    pub scale: Ratio,
    /// The computation error `F` in the coherent unit (D20).
    pub ferr: Ratio,
    /// The bound of a `+/- auto` result.
    pub bound: Option<BodyBound>,
}

/// What the front knows of a typed `fn` body (decisions N14-Q295 to N14-Q301, N14-L448).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnSummary {
    /// The results, in order.
    pub fields: Vec<BodyField>,
    /// The two-word values (`d 33 bit`).
    pub wide: Vec<BodySite>,
    /// The live `.sat` sites.
    pub sats: Vec<BodySite>,
    /// The exact program of the body, for the mid to lower (IC-QZ bump ~8Y6ZQVX, additive).
    pub ir: FnIr,
}

/// The rounding of a `RoundDiv` node (the words `.floor .ceil .trunc .round .round_even`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FnRound {
    /// Toward minus infinity.
    Floor,
    /// Toward plus infinity.
    Ceil,
    /// Toward zero.
    Trunc,
    /// To nearest, ties away from zero.
    Round,
    /// To nearest, ties to even.
    RoundEven,
}

/// One operation of a typed body, on mantissas (exact integers; the scale is the typer's business).
/// Operands are indices of earlier nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FnOp {
    /// A constant mantissa.
    Const(i128),
    /// The scalar parameter of that index in [`FnIr::params`].
    Param(u32),
    /// `a + b`.
    Add(u32, u32),
    /// `a - b`.
    Sub(u32, u32),
    /// `-a`.
    Neg(u32),
    /// `a * b`, exact.
    Mul(u32, u32),
    /// `x / by` under the rounding, `by > 0`.
    RoundDiv {
        /// The dividend.
        x: u32,
        /// The positive divisor.
        by: i128,
        /// The rounding.
        mode: FnRound,
    },
    /// `x` clamped into `lo..=hi`.
    Sat {
        /// The value.
        x: u32,
        /// Least.
        lo: i128,
        /// Greatest.
        hi: i128,
    },
    /// The larger of two.
    Max(u32, u32),
    /// The smaller of two.
    Min(u32, u32),
    /// `sin` of a `rot2<u16>` parameter node, Q15.
    Sin(u32),
    /// `cos` of a `rot2<u16>` parameter node, Q15.
    Cos(u32),
}

/// A node: its operation and the mantissa interval its result is proved to lie in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnNode {
    /// The operation.
    pub op: FnOp,
    /// Interval low end.
    pub lo: i128,
    /// Interval high end.
    pub hi: i128,
}

/// A scalar parameter of a typed body (an array or aggregate parameter is one per element).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrParam {
    /// The element as written: `ia`, `v[0]`, `v.alpha`.
    pub name: String,
    /// A `rot2<u16>` angle (its mantissa is the count, 0..=65535).
    pub angle: bool,
    /// Interval low end.
    pub lo: i128,
    /// Interval high end.
    pub hi: i128,
}

/// The program of a typed body: nodes in dependence order, the parameters in the order of the
/// signature, and the node of each stored result field, in [`FnSummary::fields`] order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FnIr {
    /// The nodes.
    pub nodes: Vec<FnNode>,
    /// The scalar parameters.
    pub params: Vec<IrParam>,
    /// One node per stored result field.
    pub results: Vec<u32>,
}

/// A `let` of a task body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    /// The name.
    pub name: Symbol,
    /// The type: the declared one, else the value's.
    pub ty: Ty,
    /// The declaration.
    pub span: Span,
}

/// An arithmetic operator; `+ - *` are exact (quartzite 3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `+`.
    Add,
    /// `-`.
    Sub,
    /// `*`.
    Mul,
}

/// The rounding of a division `a /_ b`, `a /^ b`, `a /~ b` (lithos 3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivMode {
    /// `/_`: toward negative infinity.
    Floor,
    /// `/^`: toward positive infinity.
    Ceil,
    /// `/~`: nearest, ties away from zero.
    Nearest,
}

/// The numeric kernels the body computes in integers (lithos 14.5.4, decision D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    /// `floor(sqrt(v << shift))`, shift even or odd as the result scale needs.
    Sqrt {
        /// The left shift of the argument, `2 * result_frac - arg_frac`.
        shift: u8,
    },
    /// `sin` of a `rot2<u16>` angle in Q15, within 2 LSB.
    Sin,
    /// `cos` of a `rot2<u16>` angle in Q15, within 2 LSB.
    Cos,
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    /// `==`.
    Eq,
    /// `!=`.
    Ne,
    /// `<`.
    Lt,
    /// `<=`.
    Le,
    /// `>`.
    Gt,
    /// `>=`.
    Ge,
}

/// The rounding word of a conversion to a coarser scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// `.floor`.
    Floor,
    /// `.ceil`.
    Ceil,
    /// `.trunc`.
    Trunc,
    /// `.round`: nearest, ties away from zero.
    Nearest,
}

/// The range word of a conversion whose result may leave the target interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeMode {
    /// `.wrap`.
    Wrap,
    /// `.sat`.
    Sat,
}

/// An expression of a task body, slice subset. Every numeric node is typed by the reader, so the
/// forms below are already checked: operands of `+ - ==` share a scale and a store is contained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// `true` or `false`.
    Bool(bool),
    /// A `static`, by index in [`Task::states`].
    State(u32),
    /// `not e`.
    Not(Box<Expr>),
    /// `a and b` on two `bool`s (IC-QZ bump N14-L476, additive): both operands are pure, so there is
    /// no short circuit to keep; the result is `bool`.
    And(Box<Expr>, Box<Expr>),
    /// `a or b` on two `bool`s (IC-QZ bump N14-L477, additive): pure operands as for `And`; the result
    /// is `bool`.
    Or(Box<Expr>, Box<Expr>),
    /// A number: its mantissa at the scale of its type.
    Const(i64),
    /// A `let`, by index in [`Task::locals`].
    Local(u32),
    /// `a + b`, `a - b`, `a * b`.
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// `a < b` and the other comparisons; an operand pair of one scale.
    Cmp(CmpOp, Box<Expr>, Box<Expr>),
    /// The same comparison on two words read as unsigned 32-bit (IC-QZ bump N14-L485, additive): the
    /// reader emits it when an operand is a `u32` that may exceed `i32::MAX`, and has shown both
    /// operands lie in `0..=4294967295`.
    CmpU(CmpOp, Box<Expr>, Box<Expr>),
    /// `a /_ b`, `a /^ b`, `a /~ b`: `(num << shift) / den` rounded by `mode`, at the scale of `num`;
    /// `shift` is the scale of `den`. The reader has shown `den` is never zero.
    Div {
        /// The rounding.
        mode: DivMode,
        /// The dividend.
        num: Box<Expr>,
        /// The divisor.
        den: Box<Expr>,
        /// The left shift of the dividend.
        shift: u8,
    },
    /// A numeric kernel applied to one value: `sqrt`, `sin` or `cos`.
    Kernel(Kernel, Box<Expr>),
    /// `a % b`: floor modulo, the sign of `b`. The reader has shown `b` is never zero.
    Rem(Box<Expr>, Box<Expr>),
    /// `-e`.
    Neg(Box<Expr>),
    /// The value of the `shared T` parameter `param`, read inside its `lock` (21.1; IC-QZ bump
    /// N14-L467, additive): one load of the whole object, of type `ty`.
    Shared {
        /// The index in [`Task::params`].
        param: u32,
        /// `T`, the type of the object.
        ty: Ty,
    },
    /// `e.to(T, ..)`: `e` of type `from` into the interval and scale of `to`.
    Conv {
        /// The value.
        value: Box<Expr>,
        /// The type of `value`.
        from: Num,
        /// The target.
        to: Num,
        /// The rounding word; `None` when the scale does not coarsen.
        round: Option<Round>,
        /// The range word; `None` when the result lies in `to`.
        range: Option<RangeMode>,
    },
}

/// A statement of a task body, slice subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `<state> = <expr>;`.
    Assign {
        /// The index in [`Task::states`].
        state: u32,
        /// The value.
        value: Expr,
        /// The statement.
        span: Span,
    },
    /// `<param>.set(<expr>);` on a `Pin[Output]`.
    PinSet {
        /// The index in [`Task::params`].
        param: u32,
        /// The value: `true` is "on".
        value: Expr,
        /// The statement.
        span: Span,
    },
    /// `let <name> [: T] = <expr>;`.
    Let {
        /// The index in [`Task::locals`].
        local: u32,
        /// The value.
        value: Expr,
        /// The statement.
        span: Span,
    },
    /// `if <cond> { .. } [else { .. }]`; an `else if` is an `If` alone in the else arm.
    If {
        /// The `bool` condition.
        cond: Expr,
        /// The statements when true.
        then: Vec<Stmt>,
        /// The statements when false.
        els: Vec<Stmt>,
        /// The statement.
        span: Span,
    },
    /// `<alias>.<resource>..<method>(..);`: the task names a board resource directly instead of a
    /// parameter. Stage 3 refuses it as `Q34018 context_resource_not_parameter` (20.1 rule 11;
    /// N14-L416); no later stage sees it.
    BoardPath {
        /// The path after the alias, without the method (`led` in `board.led.set(on)`).
        path: Symbol,
        /// The statement.
        span: Span,
    },
    /// `let <name> = <handle value>;`: a value of a `Sensor`, a `Latest` or a program `fn` call
    /// (IC-QZ bump ~Q8NC22A). Not a number of the interval typer: it has no [`Local`].
    Bind {
        /// The name.
        name: Symbol,
        /// What the value is.
        ty: RichTy,
        /// The value.
        value: Rich,
        /// The statement.
        span: Span,
    },
    /// `if <cond> { .. } [else { .. }]` whose condition compares values built from the handles,
    /// as `if v.hi > 31.2V` (10.1, 12.1; IC-QZ bump ~QNF1KGZ). An `else if` is a `Branch` alone in
    /// the else arm.
    Branch {
        /// The comparison, a [`Rich::Cmp`].
        cond: Rich,
        /// The statements when true.
        then: Vec<Stmt>,
        /// The statements when false.
        els: Vec<Stmt>,
        /// The statement.
        span: Span,
    },
    /// `<param>.duty(<value>) commit at <timer>.update;` on a `Pwm` or `Saturating<..>` parameter
    /// (5.1a rule 11; D15, N14-Q293; IC-QZ bump ~PBN2A1S). The write lands at the named event.
    Duty {
        /// The index in [`Task::params`].
        param: u32,
        /// The duty: a ratio, or a value built from the handles.
        value: Rich,
        /// The timer handle of the event, a top-level `let` (`tim1` of `tim1.update`).
        timer: Symbol,
        /// The event of that timer (`update`).
        event: Symbol,
        /// The event as written, for `Q03301 route_none` at the run line.
        at: Span,
        /// The statement.
        span: Span,
    },
    /// `<param>.write(<expr>);` on a `shared T` parameter (21.1; IC-QZ bump N14-L466, additive):
    /// one store of the whole object, the value already narrowed to the type `T` of the object.
    SharedWrite {
        /// The index in [`Task::params`].
        param: u32,
        /// The value, inside the interval of `T`.
        value: Expr,
        /// The statement.
        span: Span,
    },
    /// `lock <param> [budget <d>] { .. }` on a `shared T` parameter (21.1; IC-QZ bump N14-L467,
    /// additive): inside the body the object is read as an [`Expr::Shared`] and written by
    /// [`Stmt::SharedWrite`]; a `+|=` is the store of a saturating sum. IC-QZ bump N14-L468
    /// (additive): the `budget <d>` is carried as `budget_s`.
    Lock {
        /// The index in [`Task::params`].
        param: u32,
        /// The body.
        body: Vec<Stmt>,
        /// The `budget <d>` of the masked region, in seconds; none when not written.
        budget_s: Option<Exact>,
        /// The statement.
        span: Span,
    },
    /// `return;`: the release ends here (IC-QZ bump N14-L472, additive). A task has no return
    /// value, so the statement carries none.
    Return {
        /// The statement.
        span: Span,
    },
    /// `<fn>(<args>) [catch return | catch {}];`: a call of a program `fn`, its result dropped or
    /// handled (23.1; IC-QZ bump ~DCZ1CE6, additive). It is read for stage 3 (`Q34123`); stage 4
    /// does not lower a call, so a build refuses it.
    Call {
        /// The `fn` called.
        callee: Symbol,
        /// How many arguments the call passes.
        argc: u32,
        /// What follows the call.
        handler: Handler,
        /// The statement.
        span: Span,
    },
    /// `match <fn>(<args>) { <arm>, .. }` over an outcome (23.1; IC-QZ bump ~DCZ1CE6, additive).
    /// Read for stage 3 (`Q34123`); stage 4 does not lower it, so a build refuses it.
    Match {
        /// The `fn` matched.
        callee: Symbol,
        /// The arms, in order.
        arms: Vec<OutcomeArm>,
        /// The statement.
        span: Span,
    },
}

/// What follows a call statement (IC-QZ bump ~DCZ1CE6, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Handler {
    /// Nothing is written.
    Absent,
    /// `catch return`: the release ends on an error.
    Return,
    /// `catch {}`: the error is taken and nothing is done; the span is the `catch` word.
    Empty(Span),
}

/// The kind of an arm of a `match` over an outcome (IC-QZ bump ~DCZ1CE6, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutcomeArmKind {
    /// `ok(v)` or `ok`.
    Ok,
    /// `none`.
    None,
    /// `error(e)`: any error.
    ErrorAny,
    /// `error.Name`.
    ErrorMember(Symbol),
    /// `_`.
    Wild,
}

/// One arm of a [`Stmt::Match`] (IC-QZ bump ~DCZ1CE6, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeArm {
    /// What the arm takes.
    pub kind: OutcomeArmKind,
    /// Whether the body is an empty block `{}`: the arm takes its case and does nothing.
    pub empty: bool,
    /// The arm as written, from its pattern.
    pub text: Symbol,
    /// Where the pattern starts.
    pub at: Span,
}

/// What a [`Rich`] value is, as far as this toolchain types it (IC-QZ bump ~Q8NC22A).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RichTy {
    /// `x.read()`: `T +/- e ! Err`, not yet handled (12.1).
    Read,
    /// `x.get()`: `?T`, `none` until the first write (12.5).
    Get,
    /// A handled reading, a wound angle or a call result.
    Value,
}

/// A value built from the handles of a task and calls (IC-QZ bump ~Q8NC22A).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rich {
    /// `<sensor>.read()`; the index in [`Task::params`].
    Read {
        /// The `Sensor` parameter.
        param: u32,
    },
    /// `<latest>.get()`; the index in [`Task::params`].
    Get {
        /// The `Latest` parameter.
        param: u32,
    },
    /// `<v> orelse return`, `<v> catch return`: the `none` or the error ends this release.
    OrReturn(Box<Rich>),
    /// `<v>.wind(<k>)`: the `k`-fold cover of an angle, `k` a named `const` (B14.4).
    Wind {
        /// The angle.
        of: Box<Rich>,
        /// The `const` that holds `k`.
        by: Symbol,
    },
    /// A call of a program `fn`.
    Call {
        /// The function.
        callee: Symbol,
        /// The arguments, in order.
        args: Vec<Rich>,
    },
    /// `&<state>`: a reference to an aggregate `static`.
    Ref(Symbol),
    /// `<v>.<field>`.
    Field {
        /// The aggregate value.
        of: Box<Rich>,
        /// The field.
        name: Symbol,
    },
    /// `<saturating>.sat`: the saturation face of a `Saturating` parameter (5.1a).
    Sat {
        /// The parameter.
        param: u32,
    },
    /// `<l> <op> <r>` with `+ - * /` over values; not yet typed by unit (~1RD27YV).
    Bin {
        /// The operator as written.
        op: Symbol,
        /// The left operand.
        l: Box<Rich>,
        /// The right operand.
        r: Box<Rich>,
    },
    /// An integer literal argument.
    Int(i64),
    /// A ratio literal, `100%` (IC-QZ bump ~PBN2A1S).
    Ratio(Exact),
    /// A quantity literal in its base unit, `31.2V` is 31.2 `V` (IC-QZ bump ~QNF1KGZ).
    Quantity {
        /// The magnitude in the base unit.
        value: Exact,
        /// The base unit: `V`, `A`, `s` or `Hz`.
        unit: Symbol,
    },
    /// `<l> <op> <r>` with a comparison operator; a `bool` (IC-QZ bump ~QNF1KGZ).
    Cmp {
        /// The operator as written.
        op: Symbol,
        /// The left operand.
        l: Box<Rich>,
        /// The right operand.
        r: Box<Rich>,
    },
    /// A name bound by an earlier [`Stmt::Bind`].
    Bound(Symbol),
    /// `[a, b]`.
    List(Vec<Rich>),
}

/// A `task` item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// The name.
    pub name: Symbol,
    /// The parameters.
    pub params: Vec<Param>,
    /// The `static` declarations.
    pub states: Vec<State>,
    /// The `static`s of an aggregate type, initialised `.zero`, in source order.
    pub aggregates: Vec<AggState>,
    /// Every `let` of the body, in source order; a nested `let` is visible to its block only.
    pub locals: Vec<Local>,
    /// The statements after them.
    pub body: Vec<Stmt>,
    /// The item.
    pub span: Span,
}

/// An argument of a `run` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunArg {
    /// `board.<net>`: a board net, without the board alias.
    Net(Symbol),
    /// A top-level `let` by name (`ia`, or `&cause` for a reference), a handle taken at startup.
    Handle(Symbol),
}

impl RunArg {
    /// The net name, when the argument is a board net.
    #[must_use]
    pub fn net(&self) -> Option<&Symbol> {
        match self {
            RunArg::Net(n) => Some(n),
            RunArg::Handle(_) => None,
        }
    }
}

/// `run <task>(<args>) every <d> [deadline <d>] budget <d>;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The task.
    pub task: Symbol,
    /// The arguments, in parameter order.
    pub args: Vec<RunArg>,
    /// `every` in seconds.
    pub every_s: Exact,
    /// `deadline` in seconds: written, or the period under `task.deadline: period`.
    pub deadline_s: Exact,
    /// `budget` in seconds.
    pub budget_s: Exact,
    /// `<handle>.<event> -> run ..` (quartzite 22.2): the converter handle and its event that release
    /// the task; `every_s` is then the period of the trigger route. `None` for `run .. every <d>`.
    pub event: Option<(Symbol, Symbol)>,
    /// The item.
    pub span: Span,
}

/// `watchdog <w> every <d> [startup <d>] { watch <t>; .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    /// The watchdog, without the board alias.
    pub watchdog: Symbol,
    /// The kick period in seconds.
    pub every_s: Exact,
    /// The startup window in seconds: written, or the kick period (21.4).
    pub startup_s: Exact,
    /// `window p%` as a fraction of one (a kick earlier than that share of `T_hw` resets); `None`
    /// when not written.
    pub window: Option<Exact>,
    /// The watched tasks, in source order.
    pub leaves: Vec<Symbol>,
    /// The item.
    pub span: Span,
}

/// What a term of an `unmodelled` set widens (CANON K34 `term_kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermKind {
    /// `delay`.
    Delay,
    /// `add_out`.
    AddOut,
    /// `gain`.
    Gain,
    /// `param`.
    Param,
    /// `dyn`.
    Dyn,
}

/// The band of a declared term (CANON K34 `band_expr`), numbers kept as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Band {
    /// `band(lo..=hi)`.
    Range(String, String),
    /// `band(+-q)` or `band(+/-q)`.
    Sym(String),
    /// `band(<field path>)`.
    Field(Vec<Symbol>),
    /// `band(expr(..))`, the expression as written.
    Expr(String),
    /// `derived`.
    Derived,
    /// `exact`.
    Exact,
}

/// Where a declared term's number comes from (`source(..)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TermSource {
    /// A string, the authored source.
    Text(String),
    /// `proof(<ref>)`.
    Proof(String),
    /// A field path, such as `wcet.regen`.
    Path(Vec<Symbol>),
}

/// How a term is retired (`retire: ..`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retire {
    /// `proof`.
    Proof,
    /// `sim`.
    Sim,
    /// `twin`.
    Twin,
    /// `bench(<scope>)`.
    Bench(Symbol),
    /// `identify(<scope>)`.
    Identify(Symbol),
    /// `premise(<word>)`.
    Premise(Symbol),
    /// `closed(derived)`, which only the compiler writes.
    ClosedDerived,
}

/// One term of an `unmodelled` set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    /// `<name>: <kind> on <observable> = <band> source(..) retire: <level> [corrects ..]`.
    Declared {
        /// The term name, unique in its set.
        name: Symbol,
        /// What it widens.
        kind: TermKind,
        /// The observable, a name the plant's pins resolve; not resolved by this toolchain.
        observable: Symbol,
        /// The band.
        band: Band,
        /// The source.
        source: TermSource,
        /// The retire level.
        retire: Retire,
        /// The tail after `corrects`, as written.
        corrects: Option<String>,
        /// The term.
        span: Span,
    },
    /// `<name> = <path>`: a term owned elsewhere, cited and not re-banded.
    Cited {
        /// The term name.
        name: Symbol,
        /// The path cited, `board.i_a.terms.offset`.
        path: Vec<Symbol>,
        /// The term.
        span: Span,
    },
}

impl Term {
    /// The name.
    #[must_use]
    pub fn name(&self) -> &Symbol {
        match self {
            Term::Declared { name, .. } | Term::Cited { name, .. } => name,
        }
    }
}

// frob:accept DUP002 because="a plain accessor over a two-variant record, the same shape as the lir unit accessors; %s"
/// An `unmodelled <set> { .. }`, top level or owned by a task (CANON K34). Read and carried: its
/// terms are not resolved against a plant and nothing lowers them yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnmodelledSet {
    /// The set name.
    pub name: Symbol,
    /// The task that owns it; `None` for a file-level set.
    pub owner: Option<Symbol>,
    /// The terms, in source order.
    pub terms: Vec<Term>,
    /// The item.
    pub span: Span,
}

/// `require <name>: <pred> [over ..] [at ..] observe [..] [evidence <e>] [proves <ref>];`,
/// carried as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Require {
    /// The name.
    pub name: Symbol,
    /// The predicate, as written.
    pub pred: String,
    /// `over <window>`, as written.
    pub over: Option<String>,
    /// `at <point>`, as written.
    pub at: Option<String>,
    /// The `observe [..]` names; empty when the clause is absent.
    pub observe: Vec<Symbol>,
    /// `evidence <e>`.
    pub evidence: Option<Symbol>,
    /// `proved_by <ref>`, as written.
    pub proved_by: Option<String>,
    /// `proves <ref>`, as written.
    pub proves: Option<String>,
    /// The item.
    pub span: Span,
}

/// `progress <name>: on <observable> within <d> [when <expr>];`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// The name.
    pub name: Symbol,
    /// The observable.
    pub observable: Symbol,
    /// `within` in seconds.
    pub within_s: Exact,
    /// The `when` condition, as written.
    pub when: Option<String>,
    /// The item.
    pub span: Span,
}

/// `variant <name> within(<eps>);`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// The name.
    pub name: Symbol,
    /// The set named; `None` for `derived`.
    pub eps: Option<Symbol>,
    /// The item.
    pub span: Span,
}

/// The items of a program. Source order is kept in every `Vec`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Items {
    /// `policy`.
    pub policy: Policy,
    /// `runtime`; `None` when the program has no block.
    pub runtime: Option<Runtime>,
    /// Top-level `let`s.
    pub lets: Vec<Let>,
    /// `task` items.
    pub tasks: Vec<Task>,
    /// `run` lines.
    pub runs: Vec<Run>,
    /// The `watchdog` line.
    pub root: Option<Root>,
    /// `const` items.
    pub consts: Vec<ConstItem>,
    /// `layout` items.
    pub layouts: Vec<LayoutItem>,
    /// `shared` items.
    pub shared: Vec<SharedItem>,
    /// `fn` items.
    pub fns: Vec<FnItem>,
    /// `error` items (IC bump: additive).
    pub errors: Vec<crate::outcome::ErrorItem>,
    /// `unmodelled` sets, file-level and task-owned, in source order (read, not lowered).
    pub unmodelled: Vec<UnmodelledSet>,
    /// `require` claims (read, not lowered).
    pub requires: Vec<Require>,
    /// `progress` claims (read, not lowered).
    pub progress: Vec<Progress>,
    /// `variant` lines (read, not lowered).
    pub variants: Vec<Variant>,
    /// Items read and not built (`const`, `layout`, `shared`, `fn`, `plant`, a policy row), in source
    /// order, each with its place; the mid stage refuses them (IC-QZ bump ~4JFPNC2).
    pub unbuilt: Vec<Refusal>,
}

/// A checked program.
#[derive(Debug, Clone)]
pub struct Checked {
    /// The member name.
    pub program: Symbol,
    /// The typed IR.
    pub tir: Tir,
    /// The items.
    pub items: Items,
}
