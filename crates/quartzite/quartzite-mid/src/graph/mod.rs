//! Stage 3: the context graph (package WP-M1).
// Stub: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_front::{Board, Checked, FactDb};

use crate::types::{Context, MidFailure, Taken};

/// Contexts, levels, taken resources and the release table of one program.
#[derive(Debug, Clone)]
pub struct Graph {
    _private: (),
}

/// Build the context graph.
///
/// # Errors
/// [`MidFailure::User`] with `Q34018 context_resource_not_parameter`, `Q34401 runtime_entry_missing`
/// (one per entry) and the other stage-3 codes; `MidDefect::Unsupported` naming a construct outside
/// the subset.
// frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
pub fn context_graph(c: &Checked, board: &Board, facts: &FactDb) -> Result<Graph, MidFailure> {
    todo!("IC-QZ context_graph")
}

impl Graph {
    /// The contexts in unit order (29.5.5).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    pub fn contexts(&self) -> &[Context] {
        todo!("IC-QZ Graph::contexts")
    }
    /// The taken resources in ledger order (29.5.5, order of the generated startup).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    pub fn taken(&self) -> &[Taken] {
        todo!("IC-QZ Graph::taken")
    }
    /// The `runtime:` line of the build report (20.0 rule 4).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    pub fn ledger_line(&self) -> String {
        todo!("IC-QZ Graph::ledger_line")
    }
    /// The checks this build did not run (29.5.5, decision N14-Q252).
    // frob:tests crates/quartzite/quartzite-mid/tests/freeze.rs::the_stage_3_to_6_signatures_are_the_frozen_ones
    pub fn unchecked(&self) -> &[&'static str] {
        todo!("IC-QZ Graph::unchecked")
    }
}
