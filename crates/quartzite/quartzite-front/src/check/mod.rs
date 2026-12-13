//! Stages 1 and 2: parse, lower, resolve and type one program (package WP-F2).
// Stub: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use regolith_diag::Symbol;

use crate::board::Board;
use crate::facts::FactDb;
use crate::types::{Checked, File, FrontFailure};

/// Parse, lower, `resolve_and_type` and read the items of a program.
///
/// # Errors
/// [`FrontFailure::User`] holds registered codes only (`R10214 spelling_retired`,
/// `R20201 name_unresolved`, `Q07009 hardware_absent` and their kin); a form outside the subset
/// is `FrontDefect::Unsupported` naming it.
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_check_program_signature_is_the_frozen_one
pub fn check_program(
    program: &Symbol,
    sources: &[File<'_>],
    board: &Board,
    facts: &FactDb,
) -> Result<Checked, FrontFailure> {
    todo!("IC-QZ check_program")
}
