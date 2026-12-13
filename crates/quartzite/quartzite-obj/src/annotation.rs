//! The image annotation (29.5.3). No field tells one backend from another (AN1); no `ranges[]`
//! (decision N14-Q232).

use quartzite_lir::{SpanPos, Symbol, WindowKind};
use regolith_hash::Sha256;

use crate::obj::{BlockEnd, Provenance};

/// The annotation record (IC-OBJ). Every array in ascending `addr`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    /// sha256 of the ELF image bytes.
    pub image: Sha256,
    /// `functions[]`.
    pub functions: Vec<AnnFn>,
    /// `blocks[]`.
    pub blocks: Vec<AnnBlock>,
    /// `calls[]`.
    pub calls: Vec<AnnCall>,
    /// `windows[]`.
    pub windows: Vec<AnnWindow>,
    /// `contracts[]`.
    pub contracts: Vec<AnnContract>,
    /// `lines[]`.
    pub lines: Vec<AnnLine>,
}

/// `functions[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnFn {
    /// `symbol`.
    pub symbol: Symbol,
    /// `addr`.
    pub addr: u64,
    /// `size`.
    pub size: u64,
    /// `frame_bytes`.
    pub frame_bytes: u64,
    /// `context`; absent for a foreign function.
    pub context: Option<Symbol>,
    /// `provenance`.
    pub provenance: Provenance,
}

/// `kind` of a `blocks` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnnRowKind {
    /// `block`.
    Block,
    /// `pool`.
    Pool,
    /// `pad`.
    Pad,
    /// `veneer` (LK5).
    Veneer,
}

/// `bound` of a `blocks` row: extents are resolved to numbers by the linker (LK8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnnBound {
    /// A number.
    Count(u64),
    /// `unbounded`.
    Unbounded,
}

/// `blocks[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnBlock {
    /// `fn`.
    pub func: Symbol,
    /// `kind`.
    pub kind: AnnRowKind,
    /// `addr`.
    pub addr: u64,
    /// `size`.
    pub size: u64,
    /// `end`.
    pub end: Option<BlockEnd>,
    /// `bound`, where the row heads a loop.
    pub bound: Option<AnnBound>,
}

/// `calls[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnCall {
    /// `addr`.
    pub addr: u64,
    /// `targets[]`.
    pub targets: Vec<Symbol>,
}

/// `windows[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnWindow {
    /// `id`.
    pub id: u32,
    /// `kind`.
    pub kind: WindowKind,
    /// `addr_lo`.
    pub addr_lo: u64,
    /// `addr_hi`.
    pub addr_hi: u64,
}

/// `contracts[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnContract {
    /// `addr`.
    pub addr: u64,
    /// `row`.
    pub row: Symbol,
}

/// `lines[]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnLine {
    /// `addr`.
    pub addr: u64,
    /// `span`.
    pub span: SpanPos,
}

/// Canonical JSON (`"v": "1"`, `"record": "Annotation"`; 29.5.7).
pub fn annotation_to_json(a: &Annotation) -> Vec<u8> {
    todo!("IC-OBJ annotation_to_json")
}

/// Read a record written by [`annotation_to_json`].
///
/// # Errors
/// A message when the bytes are not a canonical annotation record.
pub fn annotation_from_json(bytes: &[u8]) -> Result<Annotation, String> {
    todo!("IC-OBJ annotation_from_json")
}
