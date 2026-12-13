//! `Obj@1` (29.5.2): one record per unit.

use quartzite_lir::{BoundKind, LirUnit, SectionKind, SpanPos, Symbol, WindowKind};
use quartzite_mc::McTable;
use regolith_hash::Sha256;

/// One `Obj@1` record (IC-OBJ). Array order is part of the record (OB6, 29.5.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obj {
    /// The `LIR@1` unit name; for a foreign import the 41.10a block name.
    pub unit: Symbol,
    /// The architecture profile id.
    pub arch: Symbol,
    /// The unit's context; absent for a foreign import.
    pub context: Option<Symbol>,
    /// First party or foreign.
    pub provenance: Provenance,
    /// `sections[]`.
    pub sections: Vec<ObjSection>,
    /// `symbols[]`.
    pub symbols: Vec<ObjSymbol>,
    /// `relocs[]`.
    pub relocs: Vec<ObjReloc>,
    /// `frames[]`.
    pub frames: Vec<FrameRow>,
    /// `block_map[]`.
    pub block_map: Vec<BlockRow>,
    /// `calls[]`.
    pub calls: Vec<CallRow>,
    /// `windows[]`.
    pub windows: Vec<ObjWindow>,
    /// `contracts[]`.
    pub contracts: Vec<ContractSite>,
    /// `lines[]`.
    pub lines: Vec<LineRow>,
}

/// `provenance`: `first_party` or `foreign(<block>, <sha256>)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Provenance {
    /// Written by a first-party backend.
    FirstParty,
    /// Imported from a 41.10a object.
    Foreign {
        /// The 41.10a block.
        block: Symbol,
        /// sha256 of the object bytes.
        sha256: Sha256,
    },
}

/// A validation rule of `Obj@1`. OB3 and OB6 are tested properties, not validations.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObjRule {
    /// Every code byte in exactly one `block_map` row.
    OB1,
    /// Every reached block has a row; every `bound` and `window` carried.
    OB2,
    /// Every call has a `calls` row; no other indirect branch.
    OB4,
    /// Relocation kinds come from the table.
    OB5,
    /// Loop shape kept.
    OB7,
}

/// Bytes or a size of a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionContents {
    /// `bytes`.
    Bytes(Vec<u8>),
    /// `size` (`bss`, `noinit`).
    Size(u64),
}

/// `sections[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjSection {
    /// `name`.
    pub name: Symbol,
    /// `kind`.
    pub kind: SectionKind,
    /// `place`: placement class or region (24.1a).
    pub place: Symbol,
    /// `align`.
    pub align: u64,
    /// `bytes` or `size`.
    pub contents: SectionContents,
}

/// `kind` of a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymKind {
    /// `fn`.
    Fn,
    /// `object`.
    Object,
}

/// `binding` of a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Binding {
    /// `local`.
    Local,
    /// `global`.
    Global,
    /// `weak` (foreign import only).
    Weak,
}

/// `symbols[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjSymbol {
    /// `name`.
    pub name: Symbol,
    /// `section`.
    pub section: Symbol,
    /// `offset`.
    pub offset: u64,
    /// `size`.
    pub size: u64,
    /// `kind`.
    pub kind: SymKind,
    /// `binding`.
    pub binding: Binding,
    /// `root`: a vector, a handler, the entry.
    pub root: bool,
}

/// `relocs[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjReloc {
    /// `section`.
    pub section: Symbol,
    /// `offset`.
    pub offset: u64,
    /// `kind`: a row of the architecture's `mc` table (OB5).
    pub kind: Symbol,
    /// `symbol`.
    pub symbol: Symbol,
    /// `addend`.
    pub addend: i64,
}

/// `frames[]` row (JSON key `fn` is `func` here).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameRow {
    /// `fn`.
    pub func: Symbol,
    /// `bytes`.
    pub bytes: u64,
}

/// `kind` of a `block_map` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RowKind {
    /// `block`.
    Block,
    /// `pool`.
    Pool,
    /// `pad`.
    Pad,
}

/// `end` of a `block` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockEnd {
    /// `fall`.
    Fall,
    /// `branch`.
    Branch,
    /// `ret`.
    Ret,
    /// `trap`.
    Trap,
}

/// `block_map[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockRow {
    /// `fn`.
    pub func: Symbol,
    /// `kind`.
    pub kind: RowKind,
    /// `block`: the `LIR@1` block id; absent for `pool` and `pad`.
    pub block: Option<u32>,
    /// `offset`.
    pub offset: u64,
    /// `size`.
    pub size: u64,
    /// `end`: `block` rows only.
    pub end: Option<BlockEnd>,
    /// `bound`, where the row heads a loop, as the unit wrote it.
    pub bound: Option<BoundKind>,
}

/// `calls[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRow {
    /// `fn`.
    pub func: Symbol,
    /// `offset`.
    pub offset: u64,
    /// `targets[]`: the closed target set.
    pub targets: Vec<Symbol>,
}

/// `windows[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjWindow {
    /// `id` (`w<n>` of its function).
    pub id: u32,
    /// `kind`.
    pub kind: WindowKind,
    /// `fn`.
    pub func: Symbol,
    /// `offset_lo`.
    pub offset_lo: u64,
    /// `offset_hi`.
    pub offset_hi: u64,
}

/// `contracts[]` row: a lowering-contract site (29.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractSite {
    /// `fn`.
    pub func: Symbol,
    /// `offset`.
    pub offset: u64,
    /// `row`.
    pub row: Symbol,
}

/// `lines[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRow {
    /// `fn`.
    pub func: Symbol,
    /// `offset`.
    pub offset: u64,
    /// `span`.
    pub span: SpanPos,
}

/// Canonical JSON of the record (`"v": "1"`, `"record": "Obj"`; 29.5.7).
pub fn obj_to_json(o: &Obj) -> Vec<u8> {
    todo!("IC-OBJ obj_to_json")
}

/// Read a record written by [`obj_to_json`].
///
/// # Errors
/// A message when the bytes are not a canonical `Obj@1` record.
pub fn obj_from_json(bytes: &[u8]) -> Result<Obj, String> {
    todo!("IC-OBJ obj_from_json")
}

/// The validation rules of `Obj@1`. OB2 and OB7 need the unit; a foreign import passes `None`.
pub fn validate_obj(o: &Obj, unit: Option<&LirUnit>, table: &McTable) -> Vec<ObjRule> {
    todo!("IC-OBJ validate_obj")
}
