//! The frozen types of IC-QZ that `quartzite-mid` owns (lithos 14.4; decision N14-L412).
//! No later package edits this file, except to delete a name from [`UNCHECKED_SLICE_2`] in the
//! commit that implements its check, or to add one by a decision row (N14-Q262).

use quartzite_front::{IdleMode, Init, Refusal};
use quartzite_lir::{ForeignSym, LirUnit};
use regolith_diag::{Diagnostic, Symbol};

/// A tool defect of stages 3 to 6 (exit class 3); never a user diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidDefect {
    /// A construct outside the slice subset, by name, where it has no place in a source.
    Unsupported(String),
    /// A construct of a program source outside the slice subset, at its place (decision
    /// N14-L428, the stage 3 to 6 half of N14-L417).
    UnsupportedAt(Refusal),
    /// A broken invariant of the middle end.
    Internal(String),
}

impl std::fmt::Display for MidDefect {
    /// The text of N14-L417: `<file>:<line>:<col>: not supported by this toolchain: <what>` when
    /// the defect has a place.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MidDefect::Unsupported(s) => write!(f, "not supported by this toolchain: {s}"),
            MidDefect::UnsupportedAt(r) => r.fmt(f),
            MidDefect::Internal(s) => write!(f, "internal error of the middle end: {s}"),
        }
    }
}

/// Why stages 3 to 6 stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidFailure {
    /// Registered codes only.
    User(Vec<Diagnostic>),
    /// A tool defect.
    Defect(MidDefect),
}

/// What a context is (29.5.5, generated units).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextKind {
    /// Startup, S1 to S4.
    Boot,
    /// The monitor's vector.
    Expiry,
    /// The tick handler.
    Tick,
    /// One dispatch level.
    Dispatch,
    /// A converter event handler (`rt.<converter>.<event>`): it clears the flag and releases the
    /// event runs of that converter (22.2). IC-QZ bump ~4JFPNC2 (additive variant).
    Event,
    /// A `run` instance.
    Task,
    /// S7.
    Panic,
}

/// One release a context makes: the tick releases a task every `every_ticks` entries; an event
/// context releases it on each entry (`every_ticks` is 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The released context.
    pub context: Symbol,
    /// The period in tick entries.
    pub every_ticks: u64,
}

/// A context of the graph. Its `name` is its context id and, but for `boot`, its unit name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    /// `boot`, `rt.expiry`, `rt.tick`, `rt.dispatch.<k>`, `ctx.<name>`, `rt.panic`.
    pub name: Symbol,
    /// The kind.
    pub kind: ContextKind,
    /// The derived level, 0 the most urgent; `None` for `boot`, a task and `rt.panic`.
    pub level: Option<u32>,
    /// The vector source that enters it.
    pub vector: Option<Symbol>,
    /// The dispatch context that runs a task.
    pub dispatched_by: Option<Symbol>,
    /// The releases it makes.
    pub releases: Vec<Release>,
}

/// One claimed resource (Rule T, 20.0): a row of the runtime ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    /// The resource, without the board alias.
    pub resource: Symbol,
    /// Who demanded it: a `runtime` key, a context name or `watchdog`.
    pub demander: Symbol,
    /// Its MMIO extent `[lo, hi)`; `None` for a vector.
    pub extent: Option<(u64, u64)>,
}

/// What `qz` maps to IC-OBJ's `StartupSpec`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootPlan {
    /// The `isa` of the architecture file.
    pub arch: Symbol,
    /// The `stack` space.
    pub space: Symbol,
    /// The vector list after the stack pointer word; a slot nothing binds is `None`.
    pub vectors: Vec<Option<Symbol>>,
    /// The S1 function, when S1 has a step.
    pub early: Option<Symbol>,
    /// The `noreturn` park function; with it, `early` is `() -> i1` and a false result calls it.
    pub park: Option<Symbol>,
    /// The `init:` steps.
    pub init: Vec<Init>,
    /// The function that runs the rest of S2, S3 and S4.
    pub entry: Symbol,
    /// The idle choice.
    pub idle: IdleMode,
}

/// The output of stages 4 to 6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lowered {
    /// Every unit but `startup`, in unit order (29.5.5).
    pub units: Vec<LirUnit>,
    /// The foreign symbols; empty in slice 2.
    pub foreign: Vec<ForeignSym>,
    /// The boot plan.
    pub boot: BootPlan,
    /// One report line per masked region of a `lock` body (IC-QZ bump N14-L468, additive), in
    /// the order of the tasks.
    pub regions: Vec<String>,
}

/// The checks slice 2 does not run, in the order of 29.5.5 (decisions N14-Q252, N14-Q262). `Graph::unchecked`
/// returns this list; a package deletes a name in the commit that implements its check.
pub const UNCHECKED_SLICE_2: &[&str] = &[
    "lock_pins",
    "errata",
    "electrical",
    "clock_solve",
    "clock_tolerance",
    "effect_latency",
    "rta",
    "alive_bounds",
    "kick_window",
    "monitor_cover",
    "monitor_nesting",
    "stack_guard",
    "stack_bound",
    "image_vectors",
    "image_reset_path",
    "image_segments",
    "image_extents",
    "fpu_setup",
    "unbound_vector_trap",
    "blackbox",
    "startup_time",
    "budget_estimate",
    "build_report",
    "ledger_escape",
    "runtime_entry_unused",
    "waiver_expiry",
];
