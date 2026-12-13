//! `quartzite-lir`: the `LIR@1` contract (lithos 14.4 IC-LIR; quartzite 29.5.1, 29.5.7; decision N14-L405).
//!
//! The unit type ([`unit`]), the canonical text ([`text`]: [`parse_unit`], [`print_unit`]; LV10), the
//! verifier ([`verify`]: LV1 to LV15) and the reference interpreter ([`interp`]: LI1 to LI7, integer
//! operations until stage S3). Depends on `regolith-diag` only.
//!
//! STUB (ticket ~ST200V7): the public shape is frozen from IC-LIR (14.4.2 item 1); every function that
//! decides anything is `todo!()`. Field sets of the row types not printed in IC-LIR follow their line
//! of the 29.5.7 grammar and are this task's choice (IP-10).
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables, clippy::needless_pass_by_value)]

pub mod interp;
pub mod text;
pub mod unit;
pub mod verify;

pub use interp::{
    AccessClass, AddressMap, Extent, FactRow, ForeignCall, InterpError, InterpRun, InterpWorld,
    LirTrace, LirValue, RamMode, ScriptWorld, SectionKind, TraceEnd, TraceEvent, interpret,
    print_trace,
};
pub use regolith_diag::Symbol;
pub use text::{parse_unit, print_unit};
pub use unit::{
    ArithOp, Block, BlockLine, BoundKind, BoundRow, DataKind, DivOp, FcmpPred, FloatBinOp,
    ForeignSym, IcmpPred, Init, Instr, InstrRef, IntMode, LirData, LirFn, LirSpace, LirTy, LirUnit,
    MemClass, Op, Param, Place, RangeRow, ShiftBitOp, Slot, SpanPos, SpanRow, Target, Terminator,
    UnaryOp, Value, WindowKind, WindowRow,
};
pub use verify::{LirRule, Refusal, VerifiedBuild, verify_all, verify_build, verify_unit};
