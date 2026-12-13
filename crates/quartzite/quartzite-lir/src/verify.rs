//! The verifier (29.5.1 Verifier; LV1 to LV15). A refusal is a defect of stage 6, never a user
//! diagnostic.

use regolith_diag::Symbol;

use crate::unit::{ForeignSym, InstrRef, LirUnit};

/// A rule of the `LIR@1` verifier (29.5.1).
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LirRule {
    /// SSA.
    LV1,
    /// Branch arguments match block parameters.
    LV2,
    /// Operand classes and widths; mode suffixes; canonical NaN `fconst`.
    LV3,
    /// Calls name a defined function or 41.10a symbol; acyclic call graph.
    LV4,
    /// Reducible CFG; one `bound` per loop header.
    LV5,
    /// Memory access names a declared space and one class.
    LV6,
    /// One `span` per instruction.
    LV7,
    /// Windows single-entry single-exit.
    LV8,
    /// `range` rows well formed.
    LV9,
    /// Canonical text.
    LV10,
    /// `noreturn` discipline; `unbounded` only in `noreturn`.
    LV11,
    /// Slot addresses do not escape.
    LV12,
    /// `addr` symbols and initialisers.
    LV13,
    /// Linker-defined symbols and `extent` bounds in the startup unit only.
    LV14,
    /// `mask_raise` result used only by `mask_restore`.
    LV15,
}

/// One refusal: the rule, the unit, where, and a free-text detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The rule broken.
    pub rule: LirRule,
    /// The unit.
    pub unit: Symbol,
    /// The instruction, when the rule names one.
    pub at: Option<InstrRef>,
    /// Detail for a human; not compared by tests.
    pub detail: String,
}

/// The per-unit clauses of LV1 to LV9 and LV11 to LV15.
pub fn verify_unit(unit: &LirUnit) -> Vec<Refusal> {
    todo!("IC-LIR verify_unit")
}

/// The whole-build clauses of LV4, LV11 and LV13; `units` in unit order.
pub fn verify_build(units: &[LirUnit], foreign: &[ForeignSym]) -> Vec<Refusal> {
    todo!("IC-LIR verify_build")
}

/// A build every unit of which passed [`verify_unit`] and the whole of which passed [`verify_build`].
/// Only [`verify_all`] makes one, so "verified before any backend runs" is a type fact.
#[derive(Debug, Clone, Copy)]
pub struct VerifiedBuild<'a> {
    units: &'a [LirUnit],
    foreign: &'a [ForeignSym],
}

impl<'a> VerifiedBuild<'a> {
    /// The units, in unit order.
    pub fn units(&self) -> &'a [LirUnit] {
        self.units
    }

    /// The 41.10a symbols of the build.
    pub fn foreign(&self) -> &'a [ForeignSym] {
        self.foreign
    }
}

/// [`verify_unit`] on each unit, then [`verify_build`].
///
/// # Errors
/// Every refusal found, when there is one.
pub fn verify_all<'a>(
    units: &'a [LirUnit],
    foreign: &'a [ForeignSym],
) -> Result<VerifiedBuild<'a>, Vec<Refusal>> {
    todo!("IC-LIR verify_all")
}
