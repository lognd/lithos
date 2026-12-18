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

/// IC-QZ bump N14-L503 (records N14-L502, additive): `Args.deny_unchecked`, the opt-in
/// `--deny-unchecked` flag of `check` and `build`. A frozen field set is written out whole.
#[test]
fn the_deny_unchecked_flag_is_a_frozen_field_of_args() {
    let _ = |a: qz::Args| {
        let qz::Args {
            verb: _,
            format: _,
            workspace: _,
            deny_unchecked: _,
        } = a;
    };
    assert!(std::any::type_name::<qz::Args>().ends_with("Args"));
}

/// The IC-QZ block of lithos 14.4 is the contract text: it must name every additive decision row
/// since the slice 3 freeze (N14-L428), by number, so the block and the stubs do not drift.
#[test]
fn the_ic_qz_block_names_every_bump_since_the_slice_3_freeze() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let path = root.join("docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md");
    let text = std::fs::read_to_string(&path).expect("read 14.4");
    let start = text.find("### IC-QZ (").expect("IC-QZ block");
    let end = text[start..]
        .find("\n### IC-")
        .map_or(text.len(), |n| start + n);
    let block = &text[start..end];
    for row in [
        "N14-L503", "N14-L448", "N14-L449", "N14-L450", "N14-L451", "N14-L452", "N14-L453",
        "N14-L454", "N14-L457", "N14-L459", "N14-L460", "N14-L461", "N14-L462", "N14-L466",
        "N14-L467", "N14-L468", "N14-L469", "N14-L470", "N14-L472", "N14-L476", "N14-L477",
        "N14-L478", "N14-L484", "N14-L485", "N14-L492", "N14-L494", "N14-L497", "N14-L502",
    ] {
        assert!(
            block.contains(row),
            "the IC-QZ block of 14.4 does not name {row}"
        );
    }
    // The one non-additive change since N14-L428 (Board::sysclk_hz, N14-L503): the contract text
    // states the real, fail-closed signature and no longer the removed `(&self, mode)` one.
    assert!(
        text.contains("pub fn sysclk_hz(&self) -> Result<Option<Exact>, FrontFailure>;"),
        "14.4 does not state the real Board::sysclk_hz signature"
    );
    assert!(
        !text.contains("pub fn sysclk_hz(&self, mode: &Symbol) -> Option<Exact>;"),
        "14.4 still states the removed Board::sysclk_hz signature"
    );
    for item in [
        "dec: u8",
        "deny_unchecked",
        "Expr::CmpU",
        "LetValue::Spi",
        "SharedItem",
        "ConstVal::Fixed",
    ] {
        assert!(
            block.contains(item),
            "the IC-QZ block of 14.4 does not list `{item}`"
        );
    }
}
