//! `qz` library half: the seam the build tests call in process (lithos 14.4 IC-OBJ `build_units`).
//! The seam from source, `build_program` (IC-QZ), is in `source.rs`. The command line of slice 3
//! (`docs/notes/slice3_plan.md` section 5; decision N14-L428) is `cli`, `workspace`, `select`,
//! `report` and [`run`]; `workspace` alone reads files, and `lithos-io` alone writes.
//!
//! `build_units` orders the stages: `verify_all`, lower each unit, link, `verify_image`. It opens no
//! file and spawns no process; the binary passes bytes in and writes through `lithos-io`.

use std::path::Path;

mod cli;
mod report;
mod select;
mod source;
mod workspace;

pub use cli::{ArgFailure, Args, Format, Verb, parse_args};
pub use report::{Defect, Rendered, RunOutcome, artifacts, render};
pub use select::{Selected, select_program};
pub use source::{
    Built, Graphed, ProgramFailure, ProgramInput, build_program, check_program_graph, region_table,
};
pub use workspace::{LoadFailure, Loaded, find_root, load_workspace};

use quartzite_emit::{VerifyDefect, verify_image};
use quartzite_link::{LinkInput, Linked, RegionTable, link};
use quartzite_lir::{ForeignSym, LirUnit, Refusal, verify_all};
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
/// Every object must carry the `arch` of the region table (29.5.2 `arch`); a mismatch is a
/// [`BackendDefect`], checked before the link.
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
    let vb = verify_all(units, foreign).map_err(BuildFailure::LirRefused)?;
    let mut objs = Vec::with_capacity(units.len());
    for u in units {
        let o = backend
            .lower(&vb, u, table)
            .map_err(BuildFailure::Backend)?;
        if o.arch != regions.arch {
            return Err(BuildFailure::Backend(BackendDefect::Internal(format!(
                "object of unit {} has arch {}, the region table {}",
                o.unit, o.arch, regions.arch
            ))));
        }
        objs.push(o);
    }
    let linked = link(&LinkInput {
        objs: &objs,
        regions,
        table,
    })
    .map_err(BuildFailure::Link)?;
    verify_image(&linked.image.elf, &linked.annotation, table).map_err(BuildFailure::Stage9)?;
    Ok(linked)
}

/// One invocation of the binary, everything but the process exit: parse, load, select, run the
/// stages, write through `lithos-io`, render. Never panics outward: a panic inside is caught and
/// is a tool defect of exit class 3.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn run(argv: &[String], cwd: &Path) -> Rendered {
    let _ = (argv, cwd);
    todo!("WP-Q3")
}
