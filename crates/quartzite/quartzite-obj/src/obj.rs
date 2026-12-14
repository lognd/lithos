//! `Obj@1` (29.5.2): one record per unit.

use quartzite_lir::{BoundKind, SectionKind, SpanPos, Symbol, WindowKind};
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
#[allow(clippy::too_many_lines)] // one block per array of the record
pub fn obj_to_json(o: &Obj) -> Vec<u8> {
    use crate::json::{
        arr, boolean, bound_str, end_str, hex, n, obj, provenance_str, s, section_kind_str,
        span_str, sym, window_kind_str,
    };
    let v = obj([
        ("v", Some(s("1"))),
        ("record", Some(s("Obj"))),
        ("unit", Some(sym(&o.unit))),
        ("arch", Some(sym(&o.arch))),
        ("context", o.context.as_ref().map(sym)),
        ("provenance", Some(s(provenance_str(&o.provenance)))),
        (
            "sections",
            Some(arr(&o.sections, |x| {
                let (bytes, size) = match &x.contents {
                    SectionContents::Bytes(b) => (Some(hex(b)), None),
                    SectionContents::Size(z) => (None, Some(n(*z))),
                };
                obj([
                    ("name", Some(sym(&x.name))),
                    ("kind", Some(s(section_kind_str(x.kind)))),
                    ("place", Some(sym(&x.place))),
                    ("align", Some(n(x.align))),
                    ("bytes", bytes),
                    ("size", size),
                ])
            })),
        ),
        (
            "symbols",
            Some(arr(&o.symbols, |x| {
                obj([
                    ("name", Some(sym(&x.name))),
                    ("section", Some(sym(&x.section))),
                    ("offset", Some(n(x.offset))),
                    ("size", Some(n(x.size))),
                    ("kind", Some(s(sym_kind_str(x.kind)))),
                    ("binding", Some(s(binding_str(x.binding)))),
                    ("root", Some(boolean(x.root))),
                ])
            })),
        ),
        (
            "relocs",
            Some(arr(&o.relocs, |x| {
                obj([
                    ("section", Some(sym(&x.section))),
                    ("offset", Some(n(x.offset))),
                    ("kind", Some(sym(&x.kind))),
                    ("symbol", Some(sym(&x.symbol))),
                    ("addend", Some(n(x.addend))),
                ])
            })),
        ),
        (
            "frames",
            Some(arr(&o.frames, |x| {
                obj([("fn", Some(sym(&x.func))), ("bytes", Some(n(x.bytes)))])
            })),
        ),
        (
            "block_map",
            Some(arr(&o.block_map, |x| {
                obj([
                    ("fn", Some(sym(&x.func))),
                    ("kind", Some(s(row_kind_str(x.kind)))),
                    ("block", x.block.map(n)),
                    ("offset", Some(n(x.offset))),
                    ("size", Some(n(x.size))),
                    ("end", x.end.map(|e| s(end_str(e)))),
                    ("bound", x.bound.as_ref().map(|b| s(bound_str(b)))),
                ])
            })),
        ),
        (
            "calls",
            Some(arr(&o.calls, |x| {
                obj([
                    ("fn", Some(sym(&x.func))),
                    ("offset", Some(n(x.offset))),
                    ("targets", Some(arr(&x.targets, sym))),
                ])
            })),
        ),
        (
            "windows",
            Some(arr(&o.windows, |x| {
                obj([
                    ("id", Some(n(x.id))),
                    ("kind", Some(s(window_kind_str(x.kind)))),
                    ("fn", Some(sym(&x.func))),
                    ("offset_lo", Some(n(x.offset_lo))),
                    ("offset_hi", Some(n(x.offset_hi))),
                ])
            })),
        ),
        (
            "contracts",
            Some(arr(&o.contracts, |x| {
                obj([
                    ("fn", Some(sym(&x.func))),
                    ("offset", Some(n(x.offset))),
                    ("row", Some(sym(&x.row))),
                ])
            })),
        ),
        (
            "lines",
            Some(arr(&o.lines, |x| {
                obj([
                    ("fn", Some(sym(&x.func))),
                    ("offset", Some(n(x.offset))),
                    ("span", Some(s(span_str(&x.span)))),
                ])
            })),
        ),
    ]);
    regolith_hash::canonical_json(&v)
}

fn sym_kind_str(k: SymKind) -> &'static str {
    match k {
        SymKind::Fn => "fn",
        SymKind::Object => "object",
    }
}

fn binding_str(b: Binding) -> &'static str {
    match b {
        Binding::Local => "local",
        Binding::Global => "global",
        Binding::Weak => "weak",
    }
}

fn row_kind_str(k: RowKind) -> &'static str {
    match k {
        RowKind::Block => "block",
        RowKind::Pool => "pool",
        RowKind::Pad => "pad",
    }
}

/// Read a record written by [`obj_to_json`].
///
/// # Errors
/// A message when the bytes are not a canonical `Obj@1` record.
#[allow(clippy::too_many_lines)] // one block per array of the record
pub fn obj_from_json(bytes: &[u8]) -> Result<Obj, String> {
    use crate::json::{
        Fields, as_str, boolean_of, bound_of, dec_i64, dec_u32, end_of, header, parse,
        provenance_of, section_kind_of, span_of, unhex, window_kind_of,
    };
    let mut f = Fields::of(parse(bytes)?, "Obj")?;
    header(&mut f, "Obj")?;
    let unit = f.sym("unit")?;
    let arch = f.sym("arch")?;
    let context = f.opt_str("context")?.map(Symbol::new);
    let provenance = provenance_of(&f.str("provenance")?)?;
    let sections = f
        .arr("sections")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "sections[]")?;
            let name = g.sym("name")?;
            let kind = section_kind_of(&g.str("kind")?)?;
            let place = g.sym("place")?;
            let align = g.u64("align")?;
            let contents = match (g.opt_str("bytes")?, g.opt_str("size")?) {
                (Some(b), None) => SectionContents::Bytes(unhex(&b)?),
                (None, Some(z)) => SectionContents::Size(crate::json::dec_u64(&z)?),
                _ => return Err(format!("section {name}: exactly one of bytes and size")),
            };
            g.done()?;
            Ok(ObjSection {
                name,
                kind,
                place,
                align,
                contents,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let symbols = f
        .arr("symbols")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "symbols[]")?;
            let r = ObjSymbol {
                name: g.sym("name")?,
                section: g.sym("section")?,
                offset: g.u64("offset")?,
                size: g.u64("size")?,
                kind: match g.str("kind")?.as_str() {
                    "fn" => SymKind::Fn,
                    "object" => SymKind::Object,
                    k => return Err(format!("`{k}` is no symbol kind")),
                },
                binding: match g.str("binding")?.as_str() {
                    "local" => Binding::Local,
                    "global" => Binding::Global,
                    "weak" => Binding::Weak,
                    k => return Err(format!("`{k}` is no binding")),
                },
                root: boolean_of(&g.str("root")?)?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let relocs = f
        .arr("relocs")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "relocs[]")?;
            let r = ObjReloc {
                section: g.sym("section")?,
                offset: g.u64("offset")?,
                kind: g.sym("kind")?,
                symbol: g.sym("symbol")?,
                addend: dec_i64(&g.str("addend")?)?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let frames = f
        .arr("frames")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "frames[]")?;
            let r = FrameRow {
                func: g.sym("fn")?,
                bytes: g.u64("bytes")?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let block_map = f
        .arr("block_map")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "block_map[]")?;
            let r = BlockRow {
                func: g.sym("fn")?,
                kind: match g.str("kind")?.as_str() {
                    "block" => RowKind::Block,
                    "pool" => RowKind::Pool,
                    "pad" => RowKind::Pad,
                    k => return Err(format!("`{k}` is no row kind")),
                },
                block: g.opt_str("block")?.map(|b| dec_u32(&b)).transpose()?,
                offset: g.u64("offset")?,
                size: g.u64("size")?,
                end: g.opt_str("end")?.map(|e| end_of(&e)).transpose()?,
                bound: g.opt_str("bound")?.map(|b| bound_of(&b)).transpose()?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let calls = f
        .arr("calls")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "calls[]")?;
            let r = CallRow {
                func: g.sym("fn")?,
                offset: g.u64("offset")?,
                targets: g
                    .arr("targets")?
                    .into_iter()
                    .map(|t| as_str(t).map(Symbol::new))
                    .collect::<Result<_, _>>()?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let windows = f
        .arr("windows")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "windows[]")?;
            let r = ObjWindow {
                id: dec_u32(&g.str("id")?)?,
                kind: window_kind_of(&g.str("kind")?)?,
                func: g.sym("fn")?,
                offset_lo: g.u64("offset_lo")?,
                offset_hi: g.u64("offset_hi")?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let contracts = f
        .arr("contracts")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "contracts[]")?;
            let r = ContractSite {
                func: g.sym("fn")?,
                offset: g.u64("offset")?,
                row: g.sym("row")?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let lines = f
        .arr("lines")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "lines[]")?;
            let r = LineRow {
                func: g.sym("fn")?,
                offset: g.u64("offset")?,
                span: span_of(&g.str("span")?)?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    f.done()?;
    let o = Obj {
        unit,
        arch,
        context,
        provenance,
        sections,
        symbols,
        relocs,
        frames,
        block_map,
        calls,
        windows,
        contracts,
        lines,
    };
    if obj_to_json(&o) != bytes {
        return Err("the bytes are not the canonical JSON of the record they hold".to_owned());
    }
    Ok(o)
}
