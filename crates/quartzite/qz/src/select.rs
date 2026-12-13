//! Selecting the one program of a loaded workspace (`docs/notes/slice3_plan.md` section 3.2;
//! decisions N14-Q263, N14-L418, N14-L420). Pure.
//!
//! Package WP-W implements [`select_program`]; this file is its frozen stub.

use quartzite_front::File;
use regolith_diag::Symbol;

use crate::source::ProgramInput;
use crate::workspace::{LoadFailure, Loaded};

/// The selected program: its name, the stem of its artifacts and the files of its build. The
/// files borrow the bytes of the [`Loaded`] workspace; [`Selected::input`] lends them as the
/// [`ProgramInput`] of `build_program`.
#[derive(Debug, Clone)]
pub struct Selected<'a> {
    /// The member name.
    pub program: Symbol,
    /// The artifact stem: the variant, or `@default` (N14-L422).
    pub stem: String,
    /// The member sources, `tests/` included (N14-L420), in path order.
    pub sources: Vec<File<'a>>,
    /// The carries the sources `use` (N14-L418).
    pub carries: Vec<File<'a>>,
    /// The fact files in the order of N14-Q263.
    pub facts: Vec<File<'a>>,
}

impl Selected<'_> {
    /// The input of `build_program` and `check_program_graph`.
    // frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
    pub fn input(&self) -> ProgramInput<'_> {
        ProgramInput {
            program: &self.program,
            sources: &self.sources,
            carries: &self.carries,
            facts: &self.facts,
        }
    }
}

/// The one member whose `products` holds `quartzite`, its sources, its carry and its ordered
/// fact list.
///
/// # Errors
/// [`LoadFailure::User`]: `M00104 argument_unresolved` for an undeclared variant, `R26003
/// subject_unresolved` for a missing carry (N14-L418), `Q07003 fact_duplicated_across_layers` and
/// `Q07009 hardware_absent` for the fact list (N14-Q263); [`LoadFailure::Unsupported`] for two
/// programs.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn select_program<'a>(
    l: &'a Loaded,
    variant: Option<&str>,
) -> Result<Selected<'a>, LoadFailure> {
    let _ = (l, variant);
    todo!("WP-W")
}
