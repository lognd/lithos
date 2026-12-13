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
    todo!("IC-LIR interpret")
}

/// The trace text of 29.5.7.
pub fn print_trace(t: &LirTrace) -> Vec<u8> {
    todo!("IC-LIR print_trace")
}

/// The world of a corpus case: the `script` and `[[foreign]]` of `case.toml`, consumed in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptWorld {
    loads: VecDeque<u64>,
    foreign: VecDeque<ForeignCall>,
}

impl ScriptWorld {
    /// A world that answers scripted loads from `loads` and 41.10a calls from `foreign`, in order.
    pub fn new(loads: Vec<u64>, foreign: Vec<ForeignCall>) -> ScriptWorld {
        ScriptWorld {
            loads: loads.into(),
            foreign: foreign.into(),
        }
    }
}

impl InterpWorld for ScriptWorld {
    fn load(&mut self, space: &Symbol, addr: u64, width: u8) -> Option<u64> {
        todo!("IC-LIR ScriptWorld::load")
    }

    fn store(&mut self, space: &Symbol, addr: u64, width: u8, value: u64) {
        todo!("IC-LIR ScriptWorld::store")
    }

    fn foreign(&mut self, sym: &Symbol, args: &[LirValue]) -> Option<ForeignCall> {
        todo!("IC-LIR ScriptWorld::foreign")
    }
}
