//! `quartzite-emu`: the LI5 emulator, dev-only and never shipped (quartzite 29.5.1; decision N14-Q234).
//!
//! Executes the instructions the `mc` decoder returns over the image's bytes, with scripted loads and
//! stores outside the image's RAM and flash extents, and returns the interpreter's trace type. A row it
//! has no semantics for fails as `unsupported`, never as a pass. A dev-dependency of tests only.
//!
//! STUB (ticket ~ST200V7): [`run_image`] is `todo!()`.
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_lir::{AddressMap, InterpError, InterpWorld, LirTrace};
use quartzite_mc::McTable;

/// Run a linked image from reset (Thumb: SP and PC from the first two words of `vectors`).
///
/// # Errors
/// [`InterpError::Unsupported`] on an instruction row it has no semantics for.
pub fn run_image(
    elf: &[u8],
    map: &AddressMap,
    world: &mut dyn InterpWorld,
    table: &McTable,
) -> Result<LirTrace, InterpError> {
    todo!("IC-OBJ run_image")
}
