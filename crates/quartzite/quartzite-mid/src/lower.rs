//! Stages 4 to 6: every unit but `startup`, and the boot plan (package WP-M3).
// Stub: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_front::{Board, Checked, FactDb};

use crate::graph::Graph;
use crate::types::{Lowered, MidFailure};

/// Lower a checked program and its generated runtime to `LIR@1`.
///
/// # Errors
/// [`MidFailure::User`] for a stage 4 to 6 code; `MidDefect::Unsupported` naming a construct outside
/// the subset (a masked region, 29.5.5 Intrinsic shapes).
// frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
pub fn lower(c: &Checked, g: &Graph, board: &Board, facts: &FactDb) -> Result<Lowered, MidFailure> {
    todo!("IC-QZ lower")
}
