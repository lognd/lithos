//! The reference interpreter (29.5.1 LI1 to LI7) and the trace text (29.5.7 Trace text).

use std::collections::{BTreeMap, VecDeque};

use regolith_diag::Symbol;

use crate::unit::{InstrRef, LirTy};
use crate::verify::VerifiedBuild;

/// A half-open extent `[lo, hi)`, with the load address of a `data` extent (LK8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    /// First address.
    pub lo: u64,
    /// One past the last address.
    pub hi: u64,
    /// Load image address (`data` only).
    pub load: Option<u64>,
}

/// Section kind, in the order of LK4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SectionKind {
    /// `vectors`.
    Vectors,
    /// `code`.
    Code,
    /// `rodata`.
    Rodata,
    /// `data`.
    Data,
    /// `bss`.
    Bss,
    /// `noinit`.
    Noinit,
}

/// The address map of a run (LI1): symbol to address value, the stack, the linker-defined extents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressMap {
    /// Symbol to address value (a function's is its `fn_addr` value).
    pub symbols: BTreeMap<Symbol, u64>,
    /// The `stack` space extent.
    pub stack: Extent,
    /// Linker-defined extents, keyed by region and kind.
    pub extents: BTreeMap<(Symbol, SectionKind), Extent>,
}

/// RAM mode of a run (LI1, LI6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RamMode {
    /// Each item holds its initial bytes.
    Initialised,
    /// Every `data`, `bss` and `noinit` byte starts unwritten (a startup run).
    Reset,
}

/// A typed value: the type and its bits, zero-extended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LirValue {
    /// The type.
    pub ty: LirTy,
    /// The bits.
    pub bits: u64,
}

/// The scripted answer to one 41.10a call (LI1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignCall {
    /// The result.
    pub result: Option<LirValue>,
    /// Bytes written, as (address, bytes).
    pub writes: Vec<(u64, Vec<u8>)>,
}

/// One interpreter run (LI1).
#[derive(Debug, Clone, Copy)]
pub struct InterpRun<'a> {
    /// The verified build.
    pub build: &'a VerifiedBuild<'a>,
    /// The function the run starts in.
    pub entry: &'a Symbol,
    /// Its arguments.
    pub args: &'a [LirValue],
    /// The address map.
    pub map: &'a AddressMap,
    /// The RAM mode.
    pub ram: RamMode,
    /// One step is one operation or terminator.
    pub step_limit: u64,
}

/// The script of LI1; a fake at `sim` (29.5.6).
pub trait InterpWorld {
    /// A scripted load. `None`: the script is empty, the run ends `script_end`.
    fn load(&mut self, space: &Symbol, addr: u64, width: u8) -> Option<u64>;
    /// A scripted store; changes no memory.
    fn store(&mut self, space: &Symbol, addr: u64, width: u8, value: u64);
    /// A 41.10a call. `None`: the script is empty, the run ends `script_end`.
    fn foreign(&mut self, sym: &Symbol, args: &[LirValue]) -> Option<ForeignCall>;
    /// A `wait` was traced (LI8; decision N14-L411). `false` ends the run `end idle` after it; the
    /// default never does, so a run that states no `waits` never ends at a `wait`.
    fn wait(&mut self) -> bool {
        true
    }
}

/// Class of a traced access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessClass {
    /// `volatile`.
    Volatile,
    /// `mmio1`.
    Mmio1,
}

/// One trace event (LI2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceEvent {
    /// `access ..`.
    Access {
        /// The class.
        class: AccessClass,
        /// Store (else load).
        store: bool,
        /// The space.
        space: Symbol,
        /// The address width of the space in bits: the trace prints `addr_bits / 4` digits (LI2;
        /// decision N14-L410).
        addr_bits: u8,
        /// The address.
        addr: u64,
        /// Width in bits.
        width: u8,
        /// The value loaded or stored.
        value: u64,
    },
    /// `intrinsic mask_raise <level>`.
    MaskRaise {
        /// The level.
        level: u32,
    },
    /// `intrinsic mask_restore`.
    MaskRestore,
    /// `intrinsic wait`.
    Wait,
    /// `intrinsic barrier`.
    Barrier,
    /// `intrinsic sp_set <addr>`.
    SpSet {
        /// The address.
        addr: u64,
        /// The address width of the unit's `stack` space in bits (LI2; decision N14-L410).
        addr_bits: u8,
    },
    /// `foreign @<sym>(..)`.
    Foreign {
        /// The symbol.
        sym: Symbol,
        /// The arguments.
        args: Vec<LirValue>,
    },
    /// `invalid_op @<fn> b<k>.<i>` (armed cases only, LI7).
    InvalidOp {
        /// Where.
        at: InstrRef,
    },
}

/// The premise row a `fact_violated` end names (LI3, LI6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactRow {
    /// `range @<fn> v<n>`.
    Range {
        /// The function.
        func: Symbol,
        /// The value number.
        value: u32,
    },
    /// `bound @<fn> b<k>`.
    Bound {
        /// The function.
        func: Symbol,
        /// The header block.
        block: u32,
    },
    /// `slot_init`.
    SlotInit,
    /// `ram_init`.
    RamInit,
    /// `access_outside_item`.
    AccessOutsideItem,
}

/// How a run ends (LI2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceEnd {
    /// `end ret [<value>]`.
    Ret(Option<LirValue>),
    /// `end trap #<n>`.
    Trap(u32),
    /// `end fact_violated(<row>)`.
    FactViolated(FactRow),
    /// `end script_end`.
    ScriptEnd,
    /// `end step_limit`.
    StepLimit,
    /// `end idle`: the `waits`-th `wait` of the run (LI8; decision N14-L411).
    Idle,
}

/// The trace of one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LirTrace {
    /// Events, in order.
    pub events: Vec<TraceEvent>,
    /// The end.
    pub end: TraceEnd,
}

/// A run that does not produce a trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterpError {
    /// The case is malformed (a foreign write outside an item, an unknown entry, ..).
    MalformedCase(String),
    /// `unsupported(float)` until stage S3 (LI7).
    Unsupported(&'static str),
}

/// Run the interpreter (LI1 to LI7).
///
/// # Errors
/// [`InterpError`] when the case is malformed or holds an unsupported operation.
pub fn interpret(
    run: &InterpRun<'_>,
    world: &mut dyn InterpWorld,
) -> Result<LirTrace, InterpError> {
    crate::engine::run(run, world)
}

pub use crate::engine::LirMemory;

/// Run the interpreter on the memory earlier runs of the same build and address map left (LI9;
/// decision N14-Q243). Its writes stay in `mem`; `run.ram` is not read (the memory's own mode
/// holds). Every run starts with the stack empty at the top of the `stack` extent and carries no
/// value, mask state or slot from an earlier run. `interpret(run, w)` is `interpret_in` on
/// `LirMemory::new(run.build, run.map, run.ram)`.
///
/// # Errors
/// [`InterpError`] as [`interpret`]; `MalformedCase` when `run.map` or the build is not the one
/// `mem` was made for.
pub fn interpret_in(
    run: &InterpRun<'_>,
    mem: &mut LirMemory,
    world: &mut dyn InterpWorld,
) -> Result<LirTrace, InterpError> {
    crate::engine::run_in(run, mem, world)
}

/// The trace text of 29.5.7.
///
/// An address prints with 8 digits (16 above `u32::MAX`): an event does not carry its space's
/// `bits`, and every space of the v0 corpus is 32 bits wide.
pub fn print_trace(t: &LirTrace) -> Vec<u8> {
    let mut o = String::new();
    for e in &t.events {
        let line = match e {
            TraceEvent::Access {
                class,
                store,
                space,
                addr_bits,
                addr,
                width,
                value,
            } => format!(
                "access {} {} {space} {} {width} {}",
                match class {
                    AccessClass::Volatile => "volatile",
                    AccessClass::Mmio1 => "mmio1",
                },
                if *store { "store" } else { "load" },
                value_hex(*addr, u32::from(*addr_bits)),
                value_hex(*value, u32::from(*width)),
            ),
            TraceEvent::MaskRaise { level } => format!("intrinsic mask_raise {level}"),
            TraceEvent::MaskRestore => "intrinsic mask_restore".to_owned(),
            TraceEvent::Wait => "intrinsic wait".to_owned(),
            TraceEvent::Barrier => "intrinsic barrier".to_owned(),
            TraceEvent::SpSet { addr, addr_bits } => {
                format!(
                    "intrinsic sp_set {}",
                    value_hex(*addr, u32::from(*addr_bits))
                )
            }
            TraceEvent::Foreign { sym, args } => {
                let args: Vec<String> = args.iter().map(lir_value_hex).collect();
                format!("foreign @{sym}({})", args.join(", "))
            }
            TraceEvent::InvalidOp { at } => {
                format!("invalid_op @{} b{}.{}", at.func, at.block, at.line)
            }
        };
        o.push_str(&line);
        o.push('\n');
    }
    let end = match &t.end {
        TraceEnd::Ret(None) => "end ret".to_owned(),
        TraceEnd::Ret(Some(v)) => format!("end ret {}", lir_value_hex(v)),
        TraceEnd::Trap(n) => format!("end trap #{n}"),
        TraceEnd::FactViolated(row) => format!(
            "end fact_violated({})",
            match row {
                FactRow::Range { func, value } => format!("range @{func} v{value}"),
                FactRow::Bound { func, block } => format!("bound @{func} b{block}"),
                FactRow::SlotInit => "slot_init".to_owned(),
                FactRow::RamInit => "ram_init".to_owned(),
                FactRow::AccessOutsideItem => "access_outside_item".to_owned(),
            }
        ),
        TraceEnd::ScriptEnd => "end script_end".to_owned(),
        TraceEnd::StepLimit => "end step_limit".to_owned(),
        TraceEnd::Idle => "end idle".to_owned(),
    };
    o.push_str(&end);
    o.push('\n');
    o.into_bytes()
}

/// `0x` and `width / 4` digits, at least one (`i1` prints `0x0` or `0x1`); an address is printed
/// with the `bits` of its space as the width (LI2).
fn value_hex(v: u64, width: u32) -> String {
    let digits = width.div_ceil(4).max(1) as usize;
    format!("0x{v:0digits$x}")
}

fn lir_value_hex(v: &LirValue) -> String {
    value_hex(v.bits, crate::verify::ty_bits(v.ty))
}

/// The world of a corpus case: the `script` and `[[foreign]]` of `case.toml`, consumed in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptWorld {
    loads: VecDeque<u64>,
    foreign: VecDeque<ForeignCall>,
    /// LI8 `waits`: 0 states none.
    waits: u64,
    /// `wait`s traced so far.
    waited: u64,
}

impl ScriptWorld {
    /// A world that answers scripted loads from `loads` and 41.10a calls from `foreign`, in order.
    pub fn new(loads: Vec<u64>, foreign: Vec<ForeignCall>) -> ScriptWorld {
        ScriptWorld {
            loads: loads.into(),
            foreign: foreign.into(),
            waits: 0,
            waited: 0,
        }
    }

    /// LI8 `waits = n`: the n-th `wait` ends the run `end idle`; 0 states none (decision N14-L411).
    #[must_use]
    pub fn with_waits(self, n: u64) -> ScriptWorld {
        ScriptWorld { waits: n, ..self }
    }
}

impl InterpWorld for ScriptWorld {
    fn load(&mut self, _space: &Symbol, _addr: u64, _width: u8) -> Option<u64> {
        self.loads.pop_front()
    }

    /// A scripted store changes no memory and consumes no script value (LI6).
    fn store(&mut self, _space: &Symbol, _addr: u64, _width: u8, _value: u64) {}

    fn foreign(&mut self, _sym: &Symbol, _args: &[LirValue]) -> Option<ForeignCall> {
        self.foreign.pop_front()
    }

    fn wait(&mut self) -> bool {
        self.waited += 1;
        self.waits == 0 || self.waited < self.waits
    }
}
