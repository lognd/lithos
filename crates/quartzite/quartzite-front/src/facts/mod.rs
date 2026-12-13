//! Stage 0: the fact-file compiler (quartzite 16.1b; package WP-F0).
//!
//! `compile_facts` parses every file with the shared lexer, refuses a form outside the slice
//! subset by name (`FrontDefect::Unsupported`, rule 1 of the slice 2 plan, section 4), then joins
//! the files: the architecture file first, then the part facet and the block files in the order
//! given. A reference to a peripheral, register, field or sequence that no file states is
//! `Q07009 hardware_absent`; a fact stated twice is `Q07003 fact_duplicated_across_layers`.
//!
//! Gaps against IC-QZ, kept out of the frozen types and reported, not hidden:
//! - a `sequence` whose steps fall outside `SeqStep` (a register read, `&`, `|`, `~`, `*`, a
//!   parameter written as a whole target, a clause) is not answered by [`FactDb::sequence`]; the
//!   reason is kept and read by `FactDb::sequence_refusal` inside this crate;
//! - `apply` of `clock_solved` is a list and a sequence may carry `settle` (N14-Q253), and a
//!   block states `divide` (N14-Q254); IC-QZ owes their accessors. `ClockPlan.apply` holds the
//!   first sequence of the list; the list, the settle counts and the dividers are crate-private;
//! - no 16.1b entry states the part identity, so [`FactDb::part`] is the facet's file stem;
//! - `pins`, `gpio_reset_mode` and `mpu_regions` have no public query; the board binding reads
//!   them through the crate-private ones below.

mod build;
mod syntax;

use regolith_diag::{Diagnostic, Symbol};
use regolith_num::Exact;

use crate::types::{
    ArchFacts, CacheFact, ClockPlan, FieldRef, File, FrontFailure, ImageFact, Masking,
    PeripheralFact, RegionFact, RegisterFact, ResetCauseFact, Runtime, SeqRef, SequenceFact,
    TaskLevel, VectorFact,
};

/// A block sequence the step subset cannot hold, with the reason.
#[derive(Debug, Clone)]
pub(crate) struct RefusedSequence {
    pub block: Symbol,
    pub name: Symbol,
    pub reason: String,
}

/// A `divide` entry of a block (N14-Q254): the field a sequence parameter is written to and the
/// divider of each field value.
#[derive(Debug, Clone)]
#[allow(dead_code)] // read through `FactDb::divide` once IC-QZ has the accessor (N14-Q254)
pub(crate) struct Divide {
    pub block: Symbol,
    pub param: Symbol,
    pub reg: Symbol,
    pub field: Symbol,
    pub by: Vec<u64>,
}

/// The compiled fact files of one build: one architecture file, one part facet, its block files.
#[derive(Debug, Clone)]
pub struct FactDb {
    arch: ArchFacts,
    part: Symbol,
    regions: Vec<RegionFact>,
    images: Vec<ImageFact>,
    vectors: Vec<VectorFact>,
    peripherals: Vec<PeripheralFact>,
    blocks: Vec<Symbol>,
    registers: Vec<RegisterFact>,
    sequences: Vec<SequenceFact>,
    refused: Vec<RefusedSequence>,
    caches: Vec<CacheFact>,
    reset_cause: Option<ResetCauseFact>,
    runtime_default: Option<Runtime>,
    clocks: Vec<ClockPlan>,
    clock_apply: Vec<(Symbol, Vec<SeqRef>)>,
    divides: Vec<Divide>,
    settles: Vec<(Symbol, Symbol, u64)>,
    pins: Vec<(Symbol, Symbol, u8)>,
    mpu_regions: Option<u32>,
    gpio_reset_mode: Option<Symbol>,
    /// `level.bits - priority_bits` and `priority_bits`.
    level_shift: Option<(u32, u32)>,
}

/// Compile `.qzp` and `.qzf` files (16.1b). The kind of a file is its first entry.
///
/// # Errors
/// [`FrontFailure::User`] for a registered fact code; `FrontDefect::Unsupported` naming a
/// form outside the slice subset.
// frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
// frob:tests crates/quartzite/quartzite-front/tests/facts.rs::a_fact_form_outside_the_subset_is_unsupported_naming_it
pub fn compile_facts(files: &[File<'_>]) -> Result<FactDb, FrontFailure> {
    let mut parsed = Vec::with_capacity(files.len());
    for f in files {
        parsed.push(syntax::parse_file(f.path, f.bytes)?);
    }
    build::build(&parsed)
}

impl FactDb {
    fn empty() -> FactDb {
        FactDb {
            arch: ArchFacts {
                name: Symbol::default(),
                isa: Symbol::default(),
                masking: Masking::Threshold,
                task_level: TaskLevel::Pended,
                atomic_width: 0,
                extent_align: 0,
                entry_return: 0,
                vector_base: None,
                level_bits: 0,
                idle: Vec::new(),
            },
            part: Symbol::default(),
            regions: Vec::new(),
            images: Vec::new(),
            vectors: Vec::new(),
            peripherals: Vec::new(),
            blocks: Vec::new(),
            registers: Vec::new(),
            sequences: Vec::new(),
            refused: Vec::new(),
            caches: Vec::new(),
            reset_cause: None,
            runtime_default: None,
            clocks: Vec::new(),
            clock_apply: Vec::new(),
            divides: Vec::new(),
            settles: Vec::new(),
            pins: Vec::new(),
            mpu_regions: None,
            gpio_reset_mode: None,
            level_shift: None,
        }
    }

    /// True when the peripheral exists and its block states the register and the field.
    fn resolves_field(&self, f: &FieldRef) -> bool {
        let Some(p) = self.peripheral(&f.peripheral) else {
            return false;
        };
        let Some(r) = self.register(&p.block, &f.reg) else {
            return false;
        };
        f.field
            .as_ref()
            .is_none_or(|x| r.fields.iter().any(|ff| ff.name == *x))
    }

    /// The architecture facts.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn arch(&self) -> &ArchFacts {
        &self.arch
    }
    /// The part identity the facet is for, as the manifest package names it.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn part(&self) -> &Symbol {
        &self.part
    }
    /// A region of the part.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn region(&self, name: &Symbol) -> Option<&RegionFact> {
        self.regions.iter().find(|r| r.name == *name)
    }
    /// An image slot, `board.image.<name>`.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn image(&self, name: &Symbol) -> Option<&ImageFact> {
        self.images.iter().find(|r| r.name == *name)
    }
    /// A row of the `vectors` records by its source name (`tim6`, `pendsv`, `spare(0)`).
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn vector(&self, source: &Symbol) -> Option<&VectorFact> {
        self.vectors.iter().find(|v| v.source == *source)
    }
    /// The number of words of the `vectors` item: one more than the greatest `word` stated.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn vector_words(&self) -> u32 {
        self.vectors.iter().map(|v| v.word + 1).max().unwrap_or(0)
    }
    /// The value a level field holds for the derived level `level` (0 the most urgent); `None`
    /// when the part has fewer levels.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn level_value(&self, level: u32) -> Option<u64> {
        let (shift, bits) = self.level_shift?;
        if bits < 64 && u64::from(level) >= 1u64 << bits {
            return None;
        }
        u64::from(level).checked_shl(shift)
    }
    /// A peripheral of the architecture or the part.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact> {
        self.peripherals.iter().find(|p| p.name == *name)
    }
    /// A register of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact> {
        self.registers
            .iter()
            .find(|r| r.block == *block && r.name == *reg)
    }
    /// A sequence of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<&SequenceFact> {
        self.sequences
            .iter()
            .find(|s| s.block == *block && s.name == *name)
    }
    /// A cache of the part.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn cache(&self, name: &Symbol) -> Option<&CacheFact> {
        self.caches.iter().find(|c| c.name == *name)
    }
    /// The `reset_cause` record; `None` for `reset_cause: none`.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn reset_cause(&self) -> Option<&ResetCauseFact> {
        self.reset_cause.as_ref()
    }
    /// The `runtime_default` record, names without the `board.` prefix.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn runtime_default(&self) -> Option<&Runtime> {
        self.runtime_default.as_ref()
    }
    /// The `clock_solved` entry whose `sysclk` equals `sysclk_hz`.
    ///
    /// # Errors
    /// `Q07121 fact_clock_node_missing` when the part states no such entry.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn clock_plan(&self, sysclk_hz: &Exact) -> Result<&ClockPlan, Vec<Diagnostic>> {
        self.clocks
            .iter()
            .find(|c| c.sysclk_hz == *sysclk_hz)
            .ok_or_else(|| {
                let hz = sysclk_hz
                    .to_shortest_decimal()
                    .unwrap_or_else(|_| sysclk_hz.to_canonical());
                vec![
                    Diagnostic::new(syntax::code("Q07121"))
                        .arg("peripheral", "sysclk")
                        .arg("node", format!("{hz}Hz"))
                        .arg("part", self.part.to_string()),
                ]
            })
    }

    /// The GPIO port and bit of a pin of the part's `pins` record.
    #[allow(dead_code)] // read by the board binding (WP-F1)
    pub(crate) fn pin(&self, pin: &Symbol) -> Option<(&Symbol, u8)> {
        self.pins.iter().find(|p| p.0 == *pin).map(|p| (&p.1, p.2))
    }

    /// `gpio_reset_mode:` of the part.
    #[allow(dead_code)] // read by the board binding (WP-F1)
    pub(crate) fn gpio_reset_mode(&self) -> Option<&Symbol> {
        self.gpio_reset_mode.as_ref()
    }

    /// `mpu_regions:` of the part.
    #[allow(dead_code)] // read by a later package (the stack guard)
    pub(crate) fn mpu_regions(&self) -> Option<u32> {
        self.mpu_regions
    }

    /// The whole `apply` list of a `clock_solved` entry (N14-Q253); `ClockPlan.apply` is its first.
    #[allow(dead_code)] // owed to IC-QZ by the N14-Q253 bump
    pub(crate) fn clock_apply(&self, entry: &Symbol) -> Option<&[SeqRef]> {
        self.clock_apply
            .iter()
            .find(|c| c.0 == *entry)
            .map(|c| c.1.as_slice())
    }

    /// The `divide` entry of a block for a sequence parameter (N14-Q254).
    #[allow(dead_code)] // owed to IC-QZ by the N14-Q254 bump
    pub(crate) fn divide(&self, block: &Symbol, param: &Symbol) -> Option<&Divide> {
        self.divides
            .iter()
            .find(|d| d.block == *block && d.param == *param)
    }

    /// The `settle(n, clock: sysclk)` cycle count of a sequence (N14-Q253).
    #[allow(dead_code)] // owed to IC-QZ by the N14-Q253 bump
    pub(crate) fn settle(&self, block: &Symbol, name: &Symbol) -> Option<u64> {
        self.settles
            .iter()
            .find(|s| s.0 == *block && s.1 == *name)
            .map(|s| s.2)
    }

    /// Why a sequence a block states is not answered by [`FactDb::sequence`].
    #[allow(dead_code)] // read by the packages that call sequences
    pub(crate) fn sequence_refusal(&self, block: &Symbol, name: &Symbol) -> Option<&str> {
        self.refused
            .iter()
            .find(|r| r.block == *block && r.name == *name)
            .map(|r| r.reason.as_str())
    }
}
