//! Freeze test of IC-QZ, the `qz` seam from source (lithos 14.4.2 item 1; decision N14-L412): the two
//! signatures, as function pointers. It calls neither, since both bodies are `todo!()`.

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
