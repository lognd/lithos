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
#[allow(clippy::too_many_lines)] // one block per array of the record
pub fn annotation_to_json(a: &Annotation) -> Vec<u8> {
    use crate::json::{arr, end_str, n, obj, provenance_str, s, span_str, sym, window_kind_str};
    let v = obj([
        ("v", Some(s("1"))),
        ("record", Some(s("Annotation"))),
        ("image", Some(s(a.image.to_hex()))),
        (
            "functions",
            Some(arr(&a.functions, |x| {
                obj([
                    ("symbol", Some(sym(&x.symbol))),
                    ("addr", Some(n(x.addr))),
                    ("size", Some(n(x.size))),
                    ("frame_bytes", Some(n(x.frame_bytes))),
                    ("context", x.context.as_ref().map(sym)),
                    ("provenance", Some(s(provenance_str(&x.provenance)))),
                ])
            })),
        ),
        (
            "blocks",
            Some(arr(&a.blocks, |x| {
                obj([
                    ("fn", Some(sym(&x.func))),
                    ("kind", Some(s(ann_kind_str(x.kind)))),
                    ("addr", Some(n(x.addr))),
                    ("size", Some(n(x.size))),
                    ("end", x.end.map(|e| s(end_str(e)))),
                    (
                        "bound",
                        x.bound.map(|b| match b {
                            AnnBound::Count(c) => n(c),
                            AnnBound::Unbounded => s("unbounded"),
                        }),
                    ),
                ])
            })),
        ),
        (
            "calls",
            Some(arr(&a.calls, |x| {
                obj([
                    ("addr", Some(n(x.addr))),
                    ("targets", Some(arr(&x.targets, sym))),
                ])
            })),
        ),
        (
            "windows",
            Some(arr(&a.windows, |x| {
                obj([
                    ("id", Some(n(x.id))),
                    ("kind", Some(s(window_kind_str(x.kind)))),
                    ("addr_lo", Some(n(x.addr_lo))),
                    ("addr_hi", Some(n(x.addr_hi))),
                ])
            })),
        ),
        (
            "contracts",
            Some(arr(&a.contracts, |x| {
                obj([("addr", Some(n(x.addr))), ("row", Some(sym(&x.row)))])
            })),
        ),
        (
            "lines",
            Some(arr(&a.lines, |x| {
                obj([
                    ("addr", Some(n(x.addr))),
                    ("span", Some(s(span_str(&x.span)))),
                ])
            })),
        ),
    ]);
    regolith_hash::canonical_json(&v)
}

fn ann_kind_str(k: AnnRowKind) -> &'static str {
    match k {
        AnnRowKind::Block => "block",
        AnnRowKind::Pool => "pool",
        AnnRowKind::Pad => "pad",
        AnnRowKind::Veneer => "veneer",
    }
}

/// Read a record written by [`annotation_to_json`].
///
/// # Errors
/// A message when the bytes are not a canonical annotation record.
#[allow(clippy::too_many_lines)] // one block per array of the record
pub fn annotation_from_json(bytes: &[u8]) -> Result<Annotation, String> {
    use crate::json::{
        Fields, as_str, dec_u32, dec_u64, end_of, header, parse, provenance_of, span_of,
        window_kind_of,
    };
    let mut f = Fields::of(parse(bytes)?, "Annotation")?;
    header(&mut f, "Annotation")?;
    let image = Sha256::from_hex(&f.str("image")?).map_err(|e| e.to_string())?;
    let functions = f
        .arr("functions")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "functions[]")?;
            let r = AnnFn {
                symbol: g.sym("symbol")?,
                addr: g.u64("addr")?,
                size: g.u64("size")?,
                frame_bytes: g.u64("frame_bytes")?,
                context: g.opt_str("context")?.map(Symbol::new),
                provenance: provenance_of(&g.str("provenance")?)?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let blocks = f
        .arr("blocks")?
        .into_iter()
        .map(|v| {
            let mut g = Fields::of(v, "blocks[]")?;
            let r = AnnBlock {
                func: g.sym("fn")?,
                kind: match g.str("kind")?.as_str() {
                    "block" => AnnRowKind::Block,
                    "pool" => AnnRowKind::Pool,
                    "pad" => AnnRowKind::Pad,
                    "veneer" => AnnRowKind::Veneer,
                    k => return Err(format!("`{k}` is no blocks kind")),
                },
                addr: g.u64("addr")?,
                size: g.u64("size")?,
                end: g.opt_str("end")?.map(|e| end_of(&e)).transpose()?,
                bound: g
                    .opt_str("bound")?
                    .map(|b| {
                        if b == "unbounded" {
                            Ok(AnnBound::Unbounded)
                        } else {
                            dec_u64(&b).map(AnnBound::Count)
                        }
                    })
                    .transpose()?,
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
            let r = AnnCall {
                addr: g.u64("addr")?,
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
            let r = AnnWindow {
                id: dec_u32(&g.str("id")?)?,
                kind: window_kind_of(&g.str("kind")?)?,
                addr_lo: g.u64("addr_lo")?,
                addr_hi: g.u64("addr_hi")?,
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
            let r = AnnContract {
                addr: g.u64("addr")?,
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
            let r = AnnLine {
                addr: g.u64("addr")?,
                span: span_of(&g.str("span")?)?,
            };
            g.done()?;
            Ok(r)
        })
        .collect::<Result<Vec<_>, String>>()?;
    f.done()?;
    let a = Annotation {
        image,
        functions,
        blocks,
        calls,
        windows,
        contracts,
        lines,
    };
    if annotation_to_json(&a) != bytes {
        return Err("the bytes are not the canonical JSON of the record they hold".to_owned());
    }
    Ok(a)
}
