//! Stage 0: the fact-file compiler (quartzite 16.1b; package WP-F0).
// Stub: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use regolith_diag::{Diagnostic, Symbol};
use regolith_num::Exact;

use crate::types::{
    ArchFacts, CacheFact, ClockPlan, File, FrontFailure, ImageFact, PeripheralFact, RegionFact,
    RegisterFact, ResetCauseFact, Runtime, SequenceFact, VectorFact,
};

/// The compiled fact files of one build: one architecture file, one part facet, its block files.
#[derive(Debug, Clone)]
pub struct FactDb {
    _private: (),
}

/// Compile `.qzp` and `.qzf` files (16.1b). The kind of a file is its first entry.
///
/// # Errors
/// [`FrontFailure::User`] for a registered fact code; `FrontDefect::Unsupported` naming a
/// form outside the slice subset.
// frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
pub fn compile_facts(files: &[File<'_>]) -> Result<FactDb, FrontFailure> {
    todo!("IC-QZ compile_facts")
}

impl FactDb {
    /// The architecture facts.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn arch(&self) -> &ArchFacts {
        todo!("IC-QZ FactDb::arch")
    }
    /// The part identity the facet is for, as the manifest package names it.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn part(&self) -> &Symbol {
        todo!("IC-QZ FactDb::part")
    }
    /// A region of the part.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn region(&self, name: &Symbol) -> Option<&RegionFact> {
        todo!("IC-QZ FactDb::region")
    }
    /// An image slot, `board.image.<name>`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn image(&self, name: &Symbol) -> Option<&ImageFact> {
        todo!("IC-QZ FactDb::image")
    }
    /// A row of the `vectors` records by its source name (`tim6`, `pendsv`, `spare(0)`).
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn vector(&self, source: &Symbol) -> Option<&VectorFact> {
        todo!("IC-QZ FactDb::vector")
    }
    /// The number of words of the `vectors` item: one more than the greatest `word` stated.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn vector_words(&self) -> u32 {
        todo!("IC-QZ FactDb::vector_words")
    }
    /// The value a level field holds for the derived level `level` (0 the most urgent); `None`
    /// when the part has fewer levels.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn level_value(&self, level: u32) -> Option<u64> {
        todo!("IC-QZ FactDb::level_value")
    }
    /// A peripheral of the architecture or the part.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact> {
        todo!("IC-QZ FactDb::peripheral")
    }
    /// A register of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact> {
        todo!("IC-QZ FactDb::register")
    }
    /// A sequence of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<&SequenceFact> {
        todo!("IC-QZ FactDb::sequence")
    }
    /// A cache of the part.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn cache(&self, name: &Symbol) -> Option<&CacheFact> {
        todo!("IC-QZ FactDb::cache")
    }
    /// The `reset_cause` record; `None` for `reset_cause: none`.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn reset_cause(&self) -> Option<&ResetCauseFact> {
        todo!("IC-QZ FactDb::reset_cause")
    }
    /// The `runtime_default` record, names without the `board.` prefix.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn runtime_default(&self) -> Option<&Runtime> {
        todo!("IC-QZ FactDb::runtime_default")
    }
    /// The `clock_solved` entry whose `sysclk` equals `sysclk_hz`.
    ///
    /// # Errors
    /// `Q07121 fact_clock_node_missing` when the part states no such entry.
    // frob:tests crates/quartzite/quartzite-front/tests/freeze.rs::the_fact_compiler_signatures_are_the_frozen_ones
    pub fn clock_plan(&self, sysclk_hz: &Exact) -> Result<&ClockPlan, Vec<Diagnostic>> {
        todo!("IC-QZ FactDb::clock_plan")
    }
}
