//! Stage 6 for the generated units: `rt.boot`, `rt.expiry`, `rt.tick`, `rt.dispatch.<k>`,
//! `rt.panic`, and the boot plan (package WP-M3; quartzite 29.5.5, decisions N14-Q248 to N14-Q250,
//! N14-Q252). `lower` is the entry of the build; [`generate`] is public so that it, and the runtime
//! tests of rows 92 to 96, can reach it through `quartzite_mid::rt` with the facts stated as values.
//!
//! The input is [`RtInput`]: what `lower` resolved of the checked program, the context graph and the
//! board, with every quantity an exact [`Ratio`]; facts are read through [`RtFacts`].
//!
//! What each unit holds (29.5.5):
//!
//! - `rt.boot`: `@rt.boot.early` (S1: the `reset_cause` read and clear, the re-arm of a watchdog that
//!   can run at S1) when S1 has a step, and `@rt.boot.entry` (S2 after crt0, S3, S4 in the order of
//!   N14-Q250; the S3 `apply` list with each peripheral's gate set before its first sequence, a gate
//!   set once per build, N14-Q253);
//! - `rt.expiry`: `@rt.expiry.isr` (`noreturn`) calls `@rt.panic.enter`;
//! - `rt.tick`: `@rt.tick.isr`: `clear_update`; the count `@rt.tick.count`; every `d / T_tick`-th
//!   entry the kick when every watched task's stamp is younger than its bound; for each release whose
//!   period ends, `@rt.tick.released.<name>` and the `pend` sequence of its level's vector;
//! - `rt.dispatch.<k>`: `@rt.dispatch.<k>.isr`: for each context of the level, in unit order, while
//!   its served count differs from its released count (at most [`DISPATCH_CAP`] turns an entry):
//!   `arm`, `@ctx.<name>.entry`, `disarm`, the alive stamp, the served count;
//! - `rt.panic`: `@rt.panic.enter` (`noreturn`) drives every pin with a `safe` level to it, then
//!   waits in an unbounded loop. The part states no reset sequence, so the reset of `reset_after` and
//!   `reset_system` is the watchdog's, which this path no longer kicks (`blackbox` is unchecked).
//!
//! Every runtime word is an `i32` `bss` item with one writer, read and written by one access of
//! `atomic_width` or less, so no unit holds a masked region (N14-Q248): a part whose `atomic_width` is
//! below 32 bits is `MidDefect::Unsupported`. Each runtime period is counted by a phase word that
//! wraps at the period, so the units hold no division.

mod lir;
mod mmio;
mod ratio;
mod units;

use quartzite_front::{
    CacheFact, FieldRef, IdleMode, Init, PeripheralFact, PinFact, PwmPin, RegisterFact,
    ResetCauseFact, SeqRef, SeqTarget, SeqValue, UnusedMode, VectorFact,
};
use quartzite_lir::{LirUnit, Symbol};

use crate::types::{BootPlan, Context, MidDefect, MidFailure, Taken};

pub use ratio::Ratio;
pub use units::generate;

/// The most turns one entry of a dispatch level makes for one context: a release that coalesced
/// with the one before it is served in the same entry, a third waits for the next pend.
pub const DISPATCH_CAP: u64 = 2;

/// The name of the reset function the startup unit defines (vector slot 0).
pub const RESET_FN: &str = "reset";

/// The name of the vector table item of the startup unit.
pub const VECTORS_ITEM: &str = "vectors";

/// One step of a sequence, as [`RtFacts::sequence`] gives it (16.1b, slice subset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RtStep {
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
        within_s: Ratio,
    },
    /// `<param> = value;` through a field parameter, `enable(r, field)`.
    WriteParam {
        /// The index of the field parameter.
        param: u32,
        /// The value.
        value: SeqValue,
    },
}

/// A `sequence` of a block, its `within` durations read as [`Ratio`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtSeq {
    /// The parameter names; the first is the peripheral.
    pub params: Vec<Symbol>,
    /// The steps in the order written.
    pub steps: Vec<RtStep>,
    /// `settle(n, clock: sysclk)`: `n` core cycles after the last step (decision N14-Q253).
    pub settle: Option<u64>,
}

/// The fact queries the generated units read; `FactDb` answers them in `lower`.
pub trait RtFacts {
    /// A peripheral of the architecture or the part.
    fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact>;
    /// A register of a block.
    fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact>;
    /// A sequence of a block.
    fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<RtSeq>;
    /// A row of the `vectors` records by its source name.
    fn vector(&self, source: &Symbol) -> Option<&VectorFact>;
    /// The number of words of the `vectors` item.
    fn vector_words(&self) -> u32;
    /// The value a level field holds for the derived level `level`.
    fn level_value(&self, level: u32) -> Option<u64>;
    /// A cache of the part.
    fn cache(&self, name: &Symbol) -> Option<&CacheFact>;
}

/// The revision check of the startup identity: the field read and the raw codes of `silicon_rev`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionIn {
    /// The `revision_id` field.
    pub read: FieldRef,
    /// The raw codes that name a revision of the `silicon_rev` set.
    pub accepted: Vec<u64>,
}

/// The strap read of the startup identity (the board states no pull: an external resistor sets
/// each level, the pin reads as an input after `settle_s`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrapIn {
    /// The strap pins as (port peripheral, bit), in the order written.
    pub pins: Vec<(Symbol, u8)>,
    /// The level each pin reads at a good board, `true` high.
    pub levels: Vec<bool>,
    /// The part's `input_settle` in seconds.
    pub settle_s: Ratio,
}

/// `startup.identity: check` (quartzite 16.2): the revision read, the strap read, or both. The
/// part's `gpio_reset_mode` is `analog`: a strap pin returns to analog after its read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityIn {
    /// The revision id read; `None` for `revision_id: unreadable(..)`.
    pub revision: Option<RevisionIn>,
    /// The board identity read.
    pub strap: Option<StrapIn>,
}

/// A channel claim (quartzite 5.1a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwmChannelIn {
    /// The channel number, 1 based.
    pub channel: u8,
    /// The compare value held at the end of startup.
    pub compare: u32,
    /// The pin of `out:`.
    pub out: PwmPin,
    /// The pin of `out_n:`.
    pub out_n: Option<PwmPin>,
}

/// A timer claim and its channels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwmIn {
    /// The timer.
    pub timer: Symbol,
    /// `count: .center`.
    pub center: bool,
    /// `break:` was written.
    pub brk: bool,
    /// The prescaler register value.
    pub psc: u32,
    /// The reload register value.
    pub arr: u32,
    /// The repetition register value.
    pub rcr: u32,
    /// The dead-time field and its code.
    pub dead: Option<(FieldRef, u32)>,
    /// The channels, in source order.
    pub channels: Vec<PwmChannelIn>,
}

/// A converter claim (quartzite 5.1a rule 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdcIn {
    /// The converter.
    pub converter: Symbol,
    /// The sample-time field of each channel read and the code written to it.
    pub sample: Vec<(FieldRef, u32)>,
    /// The regular sequence: the channel of each place, then the length less one.
    pub sequence: Vec<(FieldRef, u64)>,
    /// What starts its conversions.
    pub arm: AdcArm,
}

/// How a claimed converter is armed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdcArm {
    /// For a timer event: its route.
    Triggered {
        /// The route's selector codes in the converter's block, the arguments of
        /// `start_triggered`.
        start: Vec<u64>,
        /// The route's selector fields in the trigger timer's block and their codes.
        at_timer: Vec<(FieldRef, u64)>,
    },
    /// Free-running: `start_continuous`, no route.
    Continuous,
}

/// An encoder count: the timer, its reload and the pins of its two inputs (quartzite 12.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountIn {
    /// The timer.
    pub timer: Symbol,
    /// The reload register value.
    pub reload: u32,
    /// The pins of channels 1 and 2.
    pub pins: Vec<PwmPin>,
}

/// A serial port claim: the init the port needs and the pins of its lines (quartzite 19.1). No
/// queue, interrupt or transfer is lowered (R2a; the transmit path is R4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsartIn {
    /// The USART instance.
    pub peripheral: Symbol,
    /// The baud rate register value.
    pub brr: u32,
    /// Data bits of the frame, parity not counted.
    pub data_bits: u8,
    /// The parity of the frame.
    pub parity: quartzite_front::UartParity,
    /// Stop bits, 1 or 2.
    pub stop_bits: u8,
    /// The pins of `tx:` and `rx:`, those the claim names.
    pub pins: Vec<PwmPin>,
}

/// An I2C master claim: the timing word and filters its chip-data row gives (quartzite 19.1).
/// No pin, interrupt or transfer is lowered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct I2cIn {
    /// The I2C instance.
    pub peripheral: Symbol,
    /// The `TIMINGR` word.
    pub timingr: u32,
    /// `ANFOFF`: the analog noise filter is off.
    pub anfoff: bool,
    /// `DNF`: the digital noise filter length.
    pub dnf: u8,
}

/// A SPI master claim with a bus clocking: the divisor field value its `divide` entry gives
/// (quartzite 19.1). `start_spi` and `spi_cfg` run in S4; no pin, chip select or transfer is lowered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiIn {
    /// The SPI instance.
    pub peripheral: Symbol,
    /// The value of the divisor field (the index of the divider in the block's `divide` list).
    pub div: u64,
}

/// `tick: periodic(<timer>, at: <hz>)` with the band of the timer's kernel clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickIn {
    /// The timer.
    pub timer: Symbol,
    /// `at:` in Hz.
    pub hz: Ratio,
    /// The kernel clock band `(lo, hi)` in Hz, from the solved clock.
    pub kernel_hz: (Ratio, Ratio),
}

/// `budget_timer:` with the upper end of its kernel clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetIn {
    /// The timer.
    pub timer: Symbol,
    /// The upper end of its kernel clock in Hz.
    pub kernel_hi_hz: Ratio,
}

/// A `run` line of a program context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunIn {
    /// The context, `ctx.<name>`.
    pub context: Symbol,
    /// `every` in seconds.
    pub every_s: Ratio,
    /// `deadline` in seconds.
    pub deadline_s: Ratio,
    /// `budget` in seconds.
    pub budget_s: Ratio,
}

/// `watchdog <w> every <d> { watch .. }` with what the kick window reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootIn {
    /// The watchdog.
    pub watchdog: Symbol,
    /// The kick period `d` in seconds.
    pub every_s: Ratio,
    /// The leaves, task names, in source order.
    pub leaves: Vec<Symbol>,
    /// The upper end of the watchdog's kernel clock in Hz.
    pub kernel_hi_hz: Ratio,
    /// The divider each prescaler value gives, by value.
    pub dividers: Vec<u64>,
}

/// The `apply` list of the solved clock and the core clock it gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockIn {
    /// `apply:`, in the order written (decision N14-Q253).
    pub apply: Vec<SeqRef>,
    /// `sysclk:` in Hz.
    pub sysclk_hz: Ratio,
}

// frob:accept DUP002 because="RtInput is the lowering input table; a list of optional and vector fields is not shared logic; drop when frob ~ZQQAAW6 ships"
/// What the generated units are made from (resolved by `lower`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtInput {
    /// `isa:` of the architecture.
    pub isa: Symbol,
    /// `atomic_width:` in bits.
    pub atomic_width: u8,
    /// `vector_base:`, when `runtime { vectors: }` is entered.
    pub vector_base: Option<FieldRef>,
    /// The space of the `stack` region, where the runtime words lie, and its `bits`.
    pub ram: (Symbol, u8),
    /// `init:`.
    pub init: Vec<Init>,
    /// `idle:`.
    pub idle: IdleMode,
    /// The part's `reset_cause` record.
    pub reset_cause: Option<ResetCauseFact>,
    /// `startup.identity: check`: what the first step of S1 reads and compares (quartzite 16.2).
    pub identity: Option<IdentityIn>,
    /// `cache:`, in the order of the list.
    pub caches: Vec<Symbol>,
    /// The solved clock of the board's power mode.
    pub clock: Option<ClockIn>,
    /// The contexts of the graph, in unit order.
    pub contexts: Vec<Context>,
    /// The claimed resources, in ledger order.
    pub taken: Vec<Taken>,
    /// The board's `unused` line.
    pub unused: Option<UnusedMode>,
    /// The named pins, in the source order of their first naming.
    pub pins: Vec<PinFact>,
    /// The timer claims, in source order.
    pub pwm: Vec<PwmIn>,
    /// The converter claims, in source order.
    pub adc: Vec<AdcIn>,
    /// The encoder counts, in source order.
    pub count: Vec<CountIn>,
    /// The serial port claims, in source order.
    pub usart: Vec<UsartIn>,
    /// The I2C master claims, in source order.
    pub i2c: Vec<I2cIn>,
    /// The SPI master claims with a bus clocking, in source order.
    pub spi: Vec<SpiIn>,
    /// `tick:`.
    pub tick: Option<TickIn>,
    /// `budget_timer:`.
    pub budget: Option<BudgetIn>,
    /// One per program context, in unit order.
    pub runs: Vec<RunIn>,
    /// The `watchdog` line.
    pub root: Option<RootIn>,
}

/// The generated units and the boot plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtOut {
    /// `rt.boot`.
    pub boot: LirUnit,
    /// `rt.expiry`, `rt.tick`, `rt.dispatch.<k>` in the unit order of the graph.
    pub levels: Vec<LirUnit>,
    /// `rt.panic`.
    pub panic: LirUnit,
    /// The boot plan.
    pub plan: BootPlan,
}

pub(crate) fn unsupported(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Unsupported(what.into()))
}

pub(crate) fn internal(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Internal(what.into()))
}
