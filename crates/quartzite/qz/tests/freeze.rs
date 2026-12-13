//! Freeze test of IC-QZ, the `qz` seam from source (lithos 14.4.2 item 1; decision N14-L412): the two
//! signatures, as function pointers, and the command line of slice 3 (decision N14-L428). No
//! frozen function is called.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use quartzite_front::{Checked, FactDb};
use quartzite_link::RegionTable;
use quartzite_mc::McTable;
use quartzite_obj::Backend;
use qz::{Built, ProgramFailure, ProgramInput, build_program, region_table};

#[test]
fn the_seam_from_source_signatures_are_the_frozen_ones() {
    let _: fn(&Checked, &FactDb) -> Result<RegionTable, ProgramFailure> = region_table;
    let _: fn(&ProgramInput<'_>, &dyn Backend, &McTable) -> Result<Built, ProgramFailure> =
        build_program;
}

/// The command line of slice 3 (decision N14-L428): every public function bound to its frozen
/// type; none is called, since every body is `todo!()`.
#[test]
fn the_slice_3_command_line_signatures_are_the_frozen_ones() {
    use std::path::{Path, PathBuf};

    use qz::{
        ArgFailure, Args, Graphed, LoadFailure, Loaded, Rendered, RunOutcome, Selected, artifacts,
        check_program_graph, find_root, load_workspace, parse_args, render, run, select_program,
    };
    use regolith_diag::{Registry, Symbol};

    let _: fn(&[String]) -> Result<Args, ArgFailure> = parse_args;
    let _: fn(&Path) -> Result<PathBuf, LoadFailure> = find_root;
    let _: fn(&Path) -> Result<Loaded, LoadFailure> = load_workspace;
    let _: for<'a> fn(&'a Loaded, Option<&str>) -> Result<Selected<'a>, LoadFailure> =
        select_program;
    let _: fn(&ProgramInput<'_>) -> Result<Graphed, ProgramFailure> = check_program_graph;
    let _: fn(&RunOutcome, qz::Format, &Registry) -> Rendered = render;
    let _: fn(&Built, &Symbol, &str) -> Vec<(String, Vec<u8>)> = artifacts;
    let _: fn(&[String], &Path) -> Rendered = run;
    let _: for<'b> fn(&'b Selected<'static>) -> ProgramInput<'b> = Selected::input;
}
