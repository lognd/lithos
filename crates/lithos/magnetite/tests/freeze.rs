//! Freeze test of IC-MAGNETITE, the slice 3 part (decisions N14-L419, N14-L428): the two readers
//! bound to their frozen types; neither is called, since both bodies are `todo!()`.

use magnetite::{Manifest, Package, read_manifest, read_package};
use regolith_diag::Diagnostic;

#[test]
fn the_slice_3_readers_are_the_frozen_ones() {
    let _: fn(&str, &[u8]) -> Result<Manifest, Vec<Diagnostic>> = read_manifest;
    let _: fn(&str, &[u8]) -> Result<Package, Vec<Diagnostic>> = read_package;
}
