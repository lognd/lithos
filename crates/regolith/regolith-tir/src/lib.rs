//! `regolith-tir` (layer L4): name resolution, the typed IR over the type spine, `use` resolution and freshness.
//!
//! Specified by lithos 14.1 (interface contract IC-TIR, lithos 4.10; task T10); its edges are the rows of
//! lithos 14.2.2. Toolchain 0.1.
//!
//! STUB (ticket ~HPVA0FK, decision N14-L412): the part of IC-TIR that slice 2 calls, as signatures with
//! `todo!()` bodies. Not here yet, because their argument types do not exist: the `records` argument of
//! [`FactBase::load`] (IC-RECORDS-SCHEMA), the `spine` argument of [`resolve_and_type`], `TirItem`,
//! `TirValue`, `freshness_all`. A stub is never a shipped crate (14.4.2 item 2).
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use regolith_carry::{Carry, Lock};
use regolith_diag::{Diagnostic, Symbol};
use regolith_syntax::{Ast, UseHeader};
use regolith_units::UnitTable;

/// Stage 0: the accepted carries, the unit table and the lock of one build.
#[derive(Debug, Clone)]
pub struct FactBase {
    _private: (),
}

impl FactBase {
    /// Accept the carries of a build. `lock` is `None` where the caller has no `lithos.lock`.
    ///
    /// # Errors
    /// The kernel carry codes (`R008xx`) of every carry that fails acceptance.
    // frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
    pub fn load(
        carries: &[Carry],
        units: &UnitTable,
        lock: Option<&Lock>,
    ) -> Result<FactBase, Vec<Diagnostic>> {
        todo!("IC-TIR FactBase::load")
    }

    /// The accepted carries, in the order given to [`FactBase::load`].
    // frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
    pub fn carries(&self) -> &[Carry] {
        todo!("IC-TIR FactBase::carries")
    }
}

/// One resolved `use` line: its alias bound to an accepted carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// The name after `as`.
    pub alias: Symbol,
    /// The subject as the `use` line spells it, `cuprite:sensor_board@b`.
    pub subject: String,
    /// The index of the carry in [`FactBase::carries`].
    pub carry: usize,
}

/// The typed IR of one program. Forward only: a later stage never retypes.
#[derive(Debug, Clone)]
pub struct Tir {
    _private: (),
}

impl Tir {
    /// The resolved `use` lines, in source order.
    // frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
    pub fn uses(&self) -> &[Binding] {
        todo!("IC-TIR Tir::uses")
    }
}

/// Resolve one `use` header against the fact base.
///
/// # Errors
/// `R26001 no_edge` to `R26007 carry_failed`, `R26101 case_space_unmapped`.
// frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
pub fn resolve_use(u: &UseHeader, facts: &FactBase) -> Result<Binding, Vec<Diagnostic>> {
    todo!("IC-TIR resolve_use")
}

/// Resolve names and type one lowered file.
///
/// # Errors
/// The stage-2 kernel codes (`R20201 name_unresolved`, the `R25xxx` spine codes).
// frob:tests crates/regolith/regolith-tir/tests/freeze.rs::the_ic_tir_stub_signatures_are_the_frozen_ones
pub fn resolve_and_type(ast: &Ast, facts: &FactBase) -> Result<Tir, Vec<Diagnostic>> {
    todo!("IC-TIR resolve_and_type")
}
