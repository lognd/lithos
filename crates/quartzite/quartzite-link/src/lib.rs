//! `quartzite-link`: stage 8, the first-party static linker (lithos 14.4 IC-OBJ; quartzite 29.5.2
//! Linker LK1 to LK8, 29.5.3, 29.5.7 Region table).
//!
//! Slice 1 (ticket ~ST200V7): one Thumb architecture, direct branches only, the ELF writer and the
//! annotation. Not in slice 1, each a named refusal rather than a guess: veneers (LK5, stage S3),
//! the HEX, binary and `.map` writers (stage S3), foreign import ([`import_elf`]).
//!
//! A defect of a first-party input object (an unresolved or doubly defined symbol, a relocation the
//! table does not name, a `bl` that needs a veneer slice 1 does not write) is the compiler defect
//! `Q84424 link_input_defect` with a `reason` naming the cause (see `defect`; decision N14-Q240).
//! `Q84421 extern_object_escapes` stays the code of a foreign object (41.10a), refused at import.

mod elf;
mod layout;
mod resolve;

use std::collections::BTreeMap;
use std::str::FromStr;

use quartzite_lir::{AddressMap, Symbol};
use quartzite_mc::McTable;
use quartzite_obj::{Annotation, Obj};
use regolith_diag::{Code, Diagnostic};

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
    /// `[stack] size`.
    pub stack_size: u64,
    /// `[stack] top`: the stack's `hi` address when the program fixes its range
    /// (`runtime { stack: <region>[lo..hi] }`); `None` puts it at the top of the region. The run
    /// kinds of the region go below the stack, or, when they do not fit there, above it (N14-Q260).
    pub stack_top: Option<u64>,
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

/// A diagnostic of a code that CODES.md registers.
pub(crate) fn diag(code: &str) -> Diagnostic {
    Diagnostic::new(Code::from_str(code).expect("a registered code literal"))
}

/// A defect of a first-party input object, `Q84424 link_input_defect` (see the crate docs).
pub(crate) fn defect(object: &Symbol, symbol: &str, reason: impl Into<String>) -> Diagnostic {
    diag("Q84424")
        .arg("object", object.as_str())
        .arg("symbol", symbol)
        .arg("reason", reason)
}

/// Link (LK1 to LK8).
///
/// # Errors
/// `Q88001 placement_no_region`, `Q88002 placement_region_overlap`, `Q88003
/// region_capacity_exceeded`, `Q88007 placement_not_executable`; `Q84424 link_input_defect` for a
/// defect of the input objects or a form slice 1 does not link (a veneer, LK5).
pub fn link(input: &LinkInput<'_>) -> Result<Linked, Vec<Diagnostic>> {
    check_arch(input)?;
    let reach = resolve::reach(input.objs)?;
    let lay = layout::lay_out(input, &reach)?;
    let placed = resolve::relocate(input, &reach, &lay)?;
    let elf = elf::write_elf(placed);
    let annotation = resolve::annotate(input, &reach, &lay, &elf)?;
    Ok(Linked {
        image: Image {
            elf,
            hex: None,
            bin: None,
            map: None,
        },
        annotation,
        map: lay.map,
        veneers: 0,
    })
}

/// Slice 1 links Thumb objects of the region table's architecture only.
fn check_arch(input: &LinkInput<'_>) -> Result<(), Vec<Diagnostic>> {
    let arch = &input.regions.arch;
    if input.table.name().as_str() != "thumb" || !arch.as_str().starts_with("thumb") {
        return Err(vec![
            diag("Q07122")
                .arg("arch", arch.as_str())
                .arg("fact", "a link outside Thumb (slice 1 links Thumb only)"),
        ]);
    }
    let bad: Vec<Diagnostic> = input
        .objs
        .iter()
        .filter(|o| &o.arch != arch)
        .map(|o| {
            defect(
                &o.unit,
                o.arch.as_str(),
                format!("object arch {} is not the region table's {arch}", o.arch),
            )
        })
        .collect();
    if bad.is_empty() { Ok(()) } else { Err(bad) }
}

/// Import a foreign ELF object or archive into `Obj@1` with empty `block_map`, `frames`, `lines`.
///
/// Not in slice 1 (test plan section 6: foreign import is cut): every input is refused with
/// `Q84423 extern_relocation_unsupported`, never guessed at.
///
/// # Errors
/// `Q84421 extern_object_escapes`, `Q84423 extern_relocation_unsupported`.
pub fn import_elf(bytes: &[u8], block: &Symbol) -> Result<Vec<Obj>, Vec<Diagnostic>> {
    let _ = bytes;
    Err(vec![
        diag("Q84423")
            .arg("object", block.as_str())
            .arg("type", "any")
            .reason("foreign import is not implemented in slice 1 (test plan v0 section 6)"),
    ])
}
