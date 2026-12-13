//! The seam from source (lithos 14.4 IC-QZ; decision N14-L412): stages 0 to 6, then `build_units`.
//!
//! STUB (ticket ~HPVA0FK): the two functions are `todo!()`; package WP-Q writes them.
// Stub: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_front::{Checked, FactDb, File, FrontDefect};
use quartzite_link::{Linked, RegionTable};
use quartzite_lir::{ForeignSym, LirUnit};
use quartzite_mc::McTable;
use quartzite_mid::MidDefect;
use quartzite_obj::Backend;
use regolith_diag::{Diagnostic, Symbol};

use crate::BuildFailure;

/// What a build from source is given. Every file is bytes; `qz` opens none.
#[derive(Debug, Clone, Copy)]
pub struct ProgramInput<'a> {
    /// The member name.
    pub program: &'a Symbol,
    /// The `.qz` files of the member.
    pub sources: &'a [File<'a>],
    /// The `.lart` carries the program `use`s.
    pub carries: &'a [File<'a>],
    /// The `.qzp` and `.qzf` files of its packages.
    pub facts: &'a [File<'a>],
}

/// A build from source.
#[derive(Debug, Clone)]
pub struct Built {
    /// Every unit in unit order; `units[0]` is `startup`.
    pub units: Vec<LirUnit>,
    /// The foreign symbols.
    pub foreign: Vec<ForeignSym>,
    /// The region table the link read.
    pub regions: RegionTable,
    /// The link's output.
    pub linked: Linked,
    /// The `runtime:` line of the build report.
    pub ledger_line: String,
    /// Each taken resource with an MMIO extent `[lo, hi)`, in ledger order.
    pub taken: Vec<(Symbol, u64, u64)>,
    /// The checks the build did not run; not empty means the image is not a release input.
    pub unchecked: Vec<&'static str>,
}

/// Why a build from source failed. Only `User`, and `Build(BuildFailure::Link(..))`, are the
/// user's; every other variant is a tool defect (exit class 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramFailure {
    /// Registered codes of stages 0 to 6.
    User(Vec<Diagnostic>),
    /// A defect of stages 0 to 2.
    Front(FrontDefect),
    /// A defect of stages 3 to 6.
    Mid(MidDefect),
    /// A failure of `build_units`.
    Build(BuildFailure),
}

/// The region table of a program: the part's regions, the default placement of each section kind
/// and the stack of `runtime { stack: }`.
///
/// # Errors
/// [`ProgramFailure::User`] for a placement the facts cannot carry.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_seam_from_source_signatures_are_the_frozen_ones
pub fn region_table(c: &Checked, facts: &FactDb) -> Result<RegionTable, ProgramFailure> {
    todo!("IC-QZ region_table")
}

/// `compile_facts`, parse and accept the carry, `bind_board`, `check_program`, `context_graph`,
/// `lower`, `startup_unit`, `region_table`, `build_units`.
///
/// # Errors
/// The first stage that fails, as a [`ProgramFailure`].
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_seam_from_source_signatures_are_the_frozen_ones
pub fn build_program(
    input: &ProgramInput<'_>,
    backend: &dyn Backend,
    table: &McTable,
) -> Result<Built, ProgramFailure> {
    todo!("IC-QZ build_program")
}
