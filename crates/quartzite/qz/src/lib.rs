//! `qz` library half: the seam the build tests call in process (lithos 14.4 IC-OBJ `build_units`).
//!
//! Orders the stages: `verify_all`, lower each unit, link, `verify_image`. Opens no file and spawns no
//! process; the binary passes bytes in and writes through `lithos-io`.
//!
//! STUB (ticket ~ST200V7): [`build_units`] is `todo!()`.
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_emit::VerifyDefect;
use quartzite_link::{Linked, RegionTable};
use quartzite_lir::{ForeignSym, LirUnit, Refusal};
use quartzite_mc::McTable;
use quartzite_obj::{Backend, BackendDefect};
use regolith_diag::Diagnostic;

/// Why a build failed; every variant but `Link` is a tool defect (exit class 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildFailure {
    /// The verifier refused a unit (a defect of stage 6).
    LirRefused(Vec<Refusal>),
    /// The backend failed.
    Backend(BackendDefect),
    /// The linker refused the layout.
    Link(Vec<Diagnostic>),
    /// Stage 9 found a compiler defect.
    Stage9(Vec<VerifyDefect>),
}

/// `verify_all`, lower each unit, link, `verify_image`.
///
/// # Errors
/// The first stage that fails, as a [`BuildFailure`].
pub fn build_units(
    units: &[LirUnit],
    foreign: &[ForeignSym],
    backend: &dyn Backend,
    regions: &RegionTable,
    table: &McTable,
) -> Result<Linked, BuildFailure> {
    todo!("IC-OBJ build_units")
}
