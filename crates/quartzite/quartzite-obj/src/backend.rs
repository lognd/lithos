//! The one backend interface, `LIR@1 -> Obj@1` (29.5 item 2; IC-OBJ stage 7).

use quartzite_lir::{LirUnit, Symbol, VerifiedBuild};
use quartzite_mc::McTable;

use crate::obj::Obj;

/// A backend failure; never a user diagnostic (the driver reports exit class 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendDefect {
    /// An operation or shape this backend does not lower yet.
    Unsupported(&'static str),
    /// The unit needs an instruction row the architecture file does not state (`Q07009
    /// hardware_absent`, 16.1b `instructions`); the row's name.
    HardwareAbsent(&'static str),
    /// An internal error.
    Internal(String),
}

/// One row of the architecture file's `instructions` record (16.1b): an optional instruction the
/// core has and its cycle band. A worst-case bound takes `cycles_hi`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionRow {
    /// The row name of the target's table (`muls`, `sdiv`, `udiv`).
    pub row: Symbol,
    /// Least cycles.
    pub cycles_lo: u32,
    /// Greatest cycles.
    pub cycles_hi: u32,
}

/// A backend: `native(<arch>)` or `cc(<pin>)`.
pub trait Backend {
    /// `native(<arch>)` or `cc(<pin>)`.
    fn id(&self) -> Symbol;

    /// Lower one unit of a verified build (OB1 to OB7).
    ///
    /// # Errors
    /// [`BackendDefect`] when the unit cannot be lowered.
    fn lower(
        &self,
        build: &VerifiedBuild<'_>,
        unit: &LirUnit,
        table: &McTable,
    ) -> Result<Obj, BackendDefect>;

    /// This backend for a core whose architecture file states `rows`, or `None` when instruction
    /// choice does not depend on them. Without it a backend emits only the rows every core has.
    fn with_instructions(&self, rows: &[InstructionRow]) -> Option<Box<dyn Backend>> {
        let _ = rows;
        None
    }
}
