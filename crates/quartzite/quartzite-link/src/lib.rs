//! `quartzite-link`: stage 8, the first-party static linker (lithos 14.4 IC-OBJ; quartzite 29.5.2
//! Linker LK1 to LK8, 29.5.3, 29.5.7 Region table).
//!
//! STUB (ticket ~ST200V7): [`link`] and [`import_elf`] are `todo!()`.
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use std::collections::BTreeMap;

use quartzite_lir::{AddressMap, Symbol};
use quartzite_mc::McTable;
use quartzite_obj::{Annotation, Obj};
use regolith_diag::Diagnostic;

/// One `[[region]]` of `regions.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    /// `name`.
    pub name: Symbol,
    /// `space`.
    pub space: Symbol,
    /// `lo`.
    pub lo: u64,
    /// `hi` (exclusive).
    pub hi: u64,
    /// `caps` (`rx`, `rw`, ..).
    pub caps: Vec<Symbol>,
}

/// The region table of a link (`regions.toml` of 29.5.7), every placement resolved to a region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionTable {
    /// `arch`.
    pub arch: Symbol,
    /// `[[region]]` rows, in file order.
    pub regions: Vec<Region>,
    /// `[place]`: section kind or class word (and `data_load`) to region.
    pub place: BTreeMap<Symbol, Symbol>,
    /// `[stack] region`.
    pub stack_region: Symbol,
    /// `[stack] size`; at the top of the region.
    pub stack_size: u64,
}

/// The input of a link.
#[derive(Debug, Clone, Copy)]
pub struct LinkInput<'a> {
    /// Objects in unit order (LK4).
    pub objs: &'a [Obj],
    /// The region table.
    pub regions: &'a RegionTable,
    /// The architecture's table.
    pub table: &'a McTable,
}

/// The image writers' output (LK6); `elf` alone until stage S3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// The ELF image.
    pub elf: Vec<u8>,
    /// Intel HEX (stage S3).
    pub hex: Option<Vec<u8>>,
    /// Raw binary (stage S3).
    pub bin: Option<Vec<u8>>,
    /// The `.map` (stage S3).
    pub map: Option<Vec<u8>>,
}

/// The result of a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked {
    /// The image.
    pub image: Image,
    /// The annotation record.
    pub annotation: Annotation,
    /// The address map LI5 hands to the interpreter and the emulator.
    pub map: AddressMap,
    /// Veneers added (LK5).
    pub veneers: u32,
}

/// Link (LK1 to LK8).
///
/// # Errors
/// `Q88002 placement_region_overlap`, `Q88003 region_capacity_exceeded`, `Q88005 region_overlap`.
pub fn link(input: &LinkInput<'_>) -> Result<Linked, Vec<Diagnostic>> {
    todo!("IC-OBJ link")
}

/// Import a foreign ELF object or archive into `Obj@1` with empty `block_map`, `frames`, `lines`.
///
/// # Errors
/// `Q84421 extern_object_escapes`, `Q84423 extern_relocation_unsupported`.
pub fn import_elf(bytes: &[u8], block: &Symbol) -> Result<Vec<Obj>, Vec<Diagnostic>> {
    todo!("IC-OBJ import_elf")
}
