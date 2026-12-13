//! Stages 4 to 6 for a program-written body: the unit `ctx.<name>` (package WP-M2). RED: signatures
//! only, the code lands in the next commit.
#![allow(unused_variables, clippy::missing_errors_doc, clippy::must_use_candidate)]

use quartzite_front::{FactDb, PeripheralFact, PinFact, RegisterFact, SequenceFact, Task};
use quartzite_lir::{LirUnit, Symbol};

use crate::types::MidFailure;

/// One `mmio1` store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinWrite {
    /// Address.
    pub addr: u64,
    /// Value.
    pub value: u64,
    /// Width.
    pub bits: u8,
}

/// The on and off writes of an output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputOps {
    /// Net.
    pub net: Symbol,
    /// Space.
    pub space: Symbol,
    /// On.
    pub on: PinWrite,
    /// Off.
    pub off: PinWrite,
}

/// Input of one context unit.
#[derive(Debug, Clone, Copy)]
pub struct BodyInput<'a> {
    /// Unit.
    pub unit: &'a Symbol,
    /// Task.
    pub task: &'a Task,
    /// Outputs.
    pub outputs: &'a [OutputOps],
    /// Space.
    pub space: (&'a Symbol, u8),
}

/// Red stub.
pub fn output_ops(pin: &PinFact, facts: &FactDb) -> Result<OutputOps, MidFailure> {
    todo!("WP-M2 output_ops")
}
/// Red stub.
pub fn output_ops_from(pin: &PinFact, port: &PeripheralFact, set: &SequenceFact, clear: &SequenceFact, registers: &[RegisterFact]) -> Result<OutputOps, MidFailure> {
    todo!("WP-M2 output_ops_from")
}
/// Red stub.
pub fn state_symbol(unit: &Symbol, state: &Symbol) -> Symbol {
    todo!()
}
/// Red stub.
pub fn entry_symbol(unit: &Symbol) -> Symbol {
    todo!()
}
/// Red stub.
pub fn body_symbol(unit: &Symbol) -> Symbol {
    todo!()
}
/// Red stub.
pub fn task_unit(input: &BodyInput<'_>) -> Result<LirUnit, MidFailure> {
    todo!("WP-M2 task_unit")
}
