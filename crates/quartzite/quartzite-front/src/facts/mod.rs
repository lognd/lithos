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
//!   reason is kept and read by [`FactDb::sequence_refusal`];
//! - the IC-QZ bump ~QN4FGE8 made public what was crate-private here: the whole `apply` list of
//!   `clock_solved` and a sequence's `settle` (N14-Q253), a block's `divide` (N14-Q254, through
//!   [`FactDb::divide`]), the read-modify-write and field-parameter steps, and the part identity
//!   the facet states in its `part:` entry (N14-Q256, [`FactDb::part`] and [`FactDb::is_for`]);
//! - `pins` has no public query; the board binding reads it through the crate-private one below.

mod build;
mod syntax;

use regolith_diag::{Diagnostic, Span, Symbol};
use regolith_num::Exact;

use crate::types::{
    ArchFacts, CacheFact, ClockPlan, DeadTimeFact, DivideFact, FieldRef, File, FrontFailure,
    GeneratorFact, ImageFact, Masking, PeripheralFact, RegionFact, RegisterFact, ResetCauseFact,
    ResultFact, RevisionId, RouteFact, Runtime, SampleFact, SequenceFact, TaskLevel, TimingFact,
    VectorFact,
};

/// A block sequence the step subset cannot hold, with the reason.
#[derive(Debug, Clone)]
pub(crate) struct RefusedSequence {
    pub block: Symbol,
    pub name: Symbol,
    pub reason: String,
}

/// The compiled fact files of one build: one architecture file, one part facet, its block files.
#[derive(Debug, Clone)]
pub struct FactDb {
    arch: ArchFacts,
    /// The first `part:` identity; empty before the entry is read.
    part: Symbol,
    /// The `part:` identities, in the order written (N14-Q256).
    parts: Vec<Symbol>,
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
    revision_id: Option<RevisionId>,
    silicon_rev: Vec<Symbol>,
    input_settle: Option<Exact>,
    runtime_default: Option<Runtime>,
    clocks: Vec<ClockPlan>,
    divides: Vec<DivideFact>,
    timings: Vec<TimingFact>,
    pins: Vec<(Symbol, Symbol, u8)>,
    /// Pin, bound function and alternate-function number.
    pin_afs: Vec<(Symbol, Symbol, u8)>,
    dead_times: Vec<DeadTimeFact>,
    generators: Vec<GeneratorFact>,
    routes: Vec<RouteFact>,
    samples: Vec<SampleFact>,
    results: Vec<ResultFact>,
    mpu_regions: Option<u32>,
    gpio_reset_mode: Option<Symbol>,
    /// `level.bits - priority_bits` and `priority_bits`.
    level_shift: Option<(u32, u32)>,
    /// Where the facet's `part:` entry is: the place a finding about the part points at.
    facet_at: Option<Span>,
    /// Where the facet's `clock_solved` entry is.
    clock_at: Option<Span>,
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
    // frob:accept DUP002 because="FactDb empty lists one default per field; a list of initialisers has nothing to extract"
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
                instructions: Vec::new(),
            },
            part: Symbol::default(),
            parts: Vec::new(),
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
            revision_id: None,
            silicon_rev: Vec::new(),
            input_settle: None,
            runtime_default: None,
            clocks: Vec::new(),
            divides: Vec::new(),
            timings: Vec::new(),
            pins: Vec::new(),
            pin_afs: Vec::new(),
            dead_times: Vec::new(),
            generators: Vec::new(),
            routes: Vec::new(),
            samples: Vec::new(),
            results: Vec::new(),
            mpu_regions: None,
            gpio_reset_mode: None,
            level_shift: None,
            facet_at: None,
            clock_at: None,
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
    /// The part identity the facet is for, as a carry's `parts.<name>.identity` names it: the first
    /// identity of its `part:` entry (N14-Q256).
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_facet_states_its_part_identity
    pub fn part(&self) -> &Symbol {
        &self.part
    }
    /// Whether the facet's `part:` entry states `identity` (N14-Q256): the match of a board
    /// carry's MCU with the facet, never a file name.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_facet_states_its_part_identity
    // frob:tests crates/quartzite/quartzite-front/tests/board.rs::a_carry_identity_the_facet_does_not_state_is_q07009
    pub fn is_for(&self, identity: &Symbol) -> bool {
        self.parts.contains(identity)
    }
    // frob:accept DUP002 because="pin_af is a one-line lookup by its own key; extraction would not shorten it"
    /// The alternate function that puts `function` (`tim1.ch1`) on `pin`.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_pwm_timer_its_grid_and_its_pins_are_facts
    pub fn pin_af(&self, pin: &Symbol, function: &Symbol) -> Option<u8> {
        self.pin_afs
            .iter()
            .find(|(p, f, _)| p == pin && f == function)
            .map(|(_, _, af)| *af)
    }
    // frob:accept DUP002 because="dead_time is a one-line lookup by block; a generic helper would not shorten it"
    /// The dead-time grid of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_pwm_timer_its_grid_and_its_pins_are_facts
    pub fn dead_time(&self, block: &Symbol) -> Option<&DeadTimeFact> {
        self.dead_times.iter().find(|d| d.block == *block)
    }
    // frob:accept DUP002 because="generator is a one-line lookup by block and name over its own fact table"
    /// A generator of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_pwm_timer_its_grid_and_its_pins_are_facts
    pub fn generator(&self, block: &Symbol, name: &Symbol) -> Option<&GeneratorFact> {
        self.generators
            .iter()
            .find(|g| g.block == *block && g.name == *name)
    }
    /// The route that wires `generator` (`tim1`, `update`) to `input` (`trigger`) of `user`.
    pub fn route(
        &self,
        user: &Symbol,
        input: &Symbol,
        generator: (&Symbol, &Symbol),
    ) -> Option<&RouteFact> {
        self.routes.iter().find(|r| {
            r.user == *user && r.input == *input && (&r.generator.0, &r.generator.1) == generator
        })
    }
    /// The `results` record of a converter block (decision N14-Q290).
    // frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
    pub fn results(&self, block: &Symbol) -> Option<&ResultFact> {
        self.results.iter().find(|r| r.block == *block)
    }
    /// The sample-time record of a converter block.
    pub fn sample(&self, block: &Symbol) -> Option<&SampleFact> {
        self.samples.iter().find(|s| s.block == *block)
    }
    /// A region of the part.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    // frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
    pub fn region(&self, name: &Symbol) -> Option<&RegionFact> {
        self.regions.iter().find(|r| r.name == *name)
    }
    /// An image slot, `board.image.<name>`.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    // frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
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
    /// The register of `block` that has a field `field`.
    pub fn register_of(&self, block: &Symbol, field: &Symbol) -> Option<&RegisterFact> {
        self.registers
            .iter()
            .find(|r| r.block == *block && r.fields.iter().any(|f| f.name == *field))
    }
    /// A sequence of a block.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    // frob:accept DUP002 because="shape-only match with sibling readers of one record or one match arm list; fields and diagnostics differ"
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
    /// The `caches` entry of the part, in the order written; empty for a part with no cache.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn caches(&self) -> &[CacheFact] {
        &self.caches
    }
    /// The `reset_cause` record; `None` for `reset_cause: none`.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn reset_cause(&self) -> Option<&ResetCauseFact> {
        self.reset_cause.as_ref()
    }
    /// The part's `revision_id` fact; `None` when the facet states none.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_facet_states_its_identity_facts
    pub fn revision_id(&self) -> Option<&RevisionId> {
        self.revision_id.as_ref()
    }
    /// The `silicon_rev` set the part runs on, in the order written.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_facet_states_its_identity_facts
    pub fn silicon_rev(&self) -> &[Symbol] {
        &self.silicon_rev
    }
    /// `input_settle:` in seconds: how long a pin set to input waits before it is read.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_facet_states_its_identity_facts
    pub fn input_settle(&self) -> Option<&Exact> {
        self.input_settle.as_ref()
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
                let mut d = Diagnostic::new(syntax::code("Q07121"))
                    .arg("peripheral", "sysclk")
                    .arg("node", format!("{hz}Hz"))
                    .arg("part", self.part.to_string());
                if let Some(at) = self.clock_at.as_ref().or(self.facet_at.as_ref()) {
                    d = d.span(at.clone());
                }
                vec![d]
            })
    }

    /// Where the facet's `part:` entry is, its file the facet's path; `None` with no facet.
    pub(crate) fn facet_span(&self) -> Option<&Span> {
        self.facet_at.as_ref()
    }

    /// The GPIO port and bit of a pin of the part's `pins` record.
    #[allow(dead_code)] // read by the board binding (WP-F1)
    pub(crate) fn pin(&self, pin: &Symbol) -> Option<(&Symbol, u8)> {
        self.pins.iter().find(|p| p.0 == *pin).map(|p| (&p.1, p.2))
    }

    /// `gpio_reset_mode:` of the part.
    #[allow(dead_code)] // read by the board binding (WP-F1)
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn gpio_reset_mode(&self) -> Option<&Symbol> {
        self.gpio_reset_mode.as_ref()
    }

    /// `mpu_regions:` of the part.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries
    pub fn mpu_regions(&self) -> Option<u32> {
        self.mpu_regions
    }

    /// The `divide` entry of a block for a sequence parameter (N14-Q254); `None` when the block
    /// states none for it.
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::the_ic_qz_bump_answers_apply_settle_divide_and_every_g4_sequence
    pub fn divide(&self, block: &Symbol, param: &Symbol) -> Option<&DivideFact> {
        self.divides
            .iter()
            .find(|d| d.block == *block && d.param == *param)
    }

    /// The rows of the `timingr` table of a block (N14-L471 follow-up), in the order written.
    pub fn timings(&self, block: &Symbol) -> impl Iterator<Item = &TimingFact> {
        self.timings.iter().filter(move |t| t.block == *block)
    }

    /// Why a sequence a block states is not answered by [`FactDb::sequence`].
    // frob:tests crates/quartzite/quartzite-front/tests/facts.rs::a_sequence_outside_the_step_forms_is_refused_with_its_reason
    pub fn sequence_refusal(&self, block: &Symbol, name: &Symbol) -> Option<&str> {
        self.refused
            .iter()
            .find(|r| r.block == *block && r.name == *name)
            .map(|r| r.reason.as_str())
    }
}
