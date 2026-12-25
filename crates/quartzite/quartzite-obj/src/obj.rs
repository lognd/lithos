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

// frob:accept DUP002 because="record fields are read or written in turn; the matches are shape only while the fields and messages differ; drop when frob ~ZQQAAW6 ships"
/// Canonical JSON of the record (`"v": "1"`, `"record": "Obj"`; 29.5.7).
#[allow(clippy::too_many_lines)] // one block per array of the record
pub fn obj_to_json(o: &Obj) -> Vec<u8> {
    use crate::json::{arr, boolean, bound_str, hex, n, obj, provenance_str, s, span_str, sym};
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
                    ("kind", Some(s(x.kind.to_string()))),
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
                    ("kind", Some(s(x.kind.to_string()))),
                    ("binding", Some(s(x.binding.to_string()))),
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
                    ("kind", Some(s(x.kind.to_string()))),
                    ("block", x.block.map(n)),
                    ("offset", Some(n(x.offset))),
                    ("size", Some(n(x.size))),
                    ("end", x.end.map(|e| s(e.to_string()))),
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
                    ("kind", Some(s(x.kind.to_string()))),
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

// frob:accept DUP002 because="record fields are read or written in turn; the matches are shape only while the fields and messages differ; drop when frob ~ZQQAAW6 ships"
/// Read a record written by [`obj_to_json`].
///
/// # Errors
/// A message when the bytes are not a canonical `Obj@1` record.
#[allow(clippy::too_many_lines)] // one block per array of the record
pub fn obj_from_json(bytes: &[u8]) -> Result<Obj, String> {
    use crate::json::{
        Fields, as_str, boolean_of, bound_of, dec_i64, dec_u32, from_name, header, parse,
        provenance_of, rows, span_of, unhex,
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
            let kind = from_name::<SectionKind>(&g.str("kind")?, "section kind")?;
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
    let symbols = rows!(f, "symbols", "symbols[]", |g| {
        Ok(ObjSymbol {
            name: g.sym("name")?,
            section: g.sym("section")?,
            offset: g.u64("offset")?,
            size: g.u64("size")?,
            kind: from_name::<SymKind>(&g.str("kind")?, "symbol kind")?,
            binding: from_name::<Binding>(&g.str("binding")?, "binding")?,
            root: boolean_of(&g.str("root")?)?,
        })
    });
    let relocs = rows!(f, "relocs", "relocs[]", |g| {
        Ok(ObjReloc {
            section: g.sym("section")?,
            offset: g.u64("offset")?,
            kind: g.sym("kind")?,
            symbol: g.sym("symbol")?,
            addend: dec_i64(&g.str("addend")?)?,
        })
    });
    let frames = rows!(f, "frames", "frames[]", |g| {
        Ok(FrameRow {
            func: g.sym("fn")?,
            bytes: g.u64("bytes")?,
        })
    });
    let block_map = rows!(f, "block_map", "block_map[]", |g| {
        Ok(BlockRow {
            func: g.sym("fn")?,
            kind: from_name::<RowKind>(&g.str("kind")?, "row kind")?,
            block: g.opt_str("block")?.map(|b| dec_u32(&b)).transpose()?,
            offset: g.u64("offset")?,
            size: g.u64("size")?,
            end: g
                .opt_str("end")?
                .map(|e| from_name::<BlockEnd>(&e, "block end"))
                .transpose()?,
            bound: g.opt_str("bound")?.map(|b| bound_of(&b)).transpose()?,
        })
    });
    let calls = rows!(f, "calls", "calls[]", |g| {
        Ok(CallRow {
            func: g.sym("fn")?,
            offset: g.u64("offset")?,
            targets: g
                .arr("targets")?
                .into_iter()
                .map(|t| as_str(t).map(Symbol::new))
                .collect::<Result<_, _>>()?,
        })
    });
    let windows = rows!(f, "windows", "windows[]", |g| {
        Ok(ObjWindow {
            id: dec_u32(&g.str("id")?)?,
            kind: from_name::<WindowKind>(&g.str("kind")?, "window kind")?,
            func: g.sym("fn")?,
            offset_lo: g.u64("offset_lo")?,
            offset_hi: g.u64("offset_hi")?,
        })
    });
    let contracts = rows!(f, "contracts", "contracts[]", |g| {
        Ok(ContractSite {
            func: g.sym("fn")?,
            offset: g.u64("offset")?,
            row: g.sym("row")?,
        })
    });
    let lines = rows!(f, "lines", "lines[]", |g| {
        Ok(LineRow {
            func: g.sym("fn")?,
            offset: g.u64("offset")?,
            span: span_of(&g.str("span")?)?,
        })
    });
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
