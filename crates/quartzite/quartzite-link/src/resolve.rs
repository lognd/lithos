//! Symbol resolution and reachability (LK2), relocation (29.5.7 kinds), the annotation (29.5.3).

use std::collections::BTreeMap;

use quartzite_lir::{BoundKind, DataKind, SectionKind, Symbol};
use quartzite_mc::{McInstr, encode};
use quartzite_obj::{
    AnnBlock, AnnBound, AnnCall, AnnContract, AnnFn, AnnLine, AnnRowKind, AnnWindow, Annotation,
    Binding, Obj, ObjSection, RowKind, SectionContents, SymKind,
};
use regolith_diag::Diagnostic;

use crate::elf::{Chunk, Placed};
use crate::layout::Lay;
use crate::{LinkInput, defect};

/// A linker-defined name (LK8).
pub(crate) fn is_lk(name: &str) -> bool {
    name.starts_with("__lk.")
}

/// Which sections are placed, and how names resolve.
pub(crate) struct Reach {
    /// `[obj][section]`: reached from a root.
    pub reached: Vec<Vec<bool>>,
    /// Global and weak definitions: name to `(obj, symbol)`; a global beats a weak, the first weak
    /// in unit order beats a later one (29.5.2 Foreign import, LK4).
    globals: BTreeMap<Symbol, (usize, usize)>,
}

impl Reach {
    /// The definition `name` means in object `oi`: a local of `oi` first, else a global.
    pub(crate) fn resolve(&self, objs: &[Obj], oi: usize, name: &str) -> Option<(usize, usize)> {
        objs[oi]
            .symbols
            .iter()
            .position(|s| s.binding == Binding::Local && s.name.as_str() == name)
            .map(|si| (oi, si))
            .or_else(|| self.globals.get(&Symbol::new(name)).copied())
    }
}

/// The index of section `name` in `o`.
pub(crate) fn section_index(o: &Obj, name: &Symbol) -> Option<usize> {
    o.sections.iter().position(|s| &s.name == name)
}

/// The size of a section in bytes.
pub(crate) fn section_size(s: &ObjSection) -> u64 {
    match &s.contents {
        SectionContents::Bytes(b) => b.len() as u64,
        SectionContents::Size(n) => *n,
    }
}

/// The section that holds the `symbols[]` row of function `func` in `o`, and its index.
pub(crate) fn fn_section(o: &Obj, func: &Symbol) -> Option<(usize, u64)> {
    let s = o.symbols.iter().find(|s| &s.name == func)?;
    Some((section_index(o, &s.section)?, s.offset))
}

/// LK2: resolve every reference and mark the sections a root reaches.
pub(crate) fn reach(objs: &[Obj]) -> Result<Reach, Vec<Diagnostic>> {
    let mut bad = Vec::new();
    let mut globals: BTreeMap<Symbol, (usize, usize)> = BTreeMap::new();
    for (oi, o) in objs.iter().enumerate() {
        for (si, s) in o.symbols.iter().enumerate() {
            if section_index(o, &s.section).is_none() {
                bad.push(defect(
                    &o.unit,
                    s.name.as_str(),
                    format!("symbol names section {}, which the object lacks", s.section),
                ));
            }
            if is_lk(s.name.as_str()) {
                bad.push(defect(
                    &o.unit,
                    s.name.as_str(),
                    "a unit defines a linker-defined name (LV14)",
                ));
            }
            match s.binding {
                Binding::Local => {}
                Binding::Global => match globals.get(&s.name) {
                    Some(&(pj, pk)) if objs[pj].symbols[pk].binding == Binding::Global => {
                        bad.push(defect(
                            &o.unit,
                            s.name.as_str(),
                            format!("defined global twice (also in {})", objs[pj].unit),
                        ));
                    }
                    _ => {
                        globals.insert(s.name.clone(), (oi, si));
                    }
                },
                Binding::Weak => {
                    globals.entry(s.name.clone()).or_insert((oi, si));
                }
            }
        }
    }
    let mut r = Reach {
        reached: objs.iter().map(|o| vec![false; o.sections.len()]).collect(),
        globals,
    };
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut work: Vec<(usize, usize)> = Vec::new();
    for (oi, o) in objs.iter().enumerate() {
        for s in o.symbols.iter().filter(|s| s.root) {
            if let Some(si) = section_index(o, &s.section) {
                work.push((oi, si));
            }
        }
    }
    while let Some((oi, si)) = work.pop() {
        if r.reached[oi][si] {
            continue;
        }
        r.reached[oi][si] = true;
        let o = &objs[oi];
        let sec = &o.sections[si].name;
        let mut refs: Vec<&Symbol> = o
            .relocs
            .iter()
            .filter(|x| &x.section == sec)
            .map(|x| &x.symbol)
            .collect();
        for c in &o.calls {
            if fn_section(o, &c.func).map(|(k, _)| k) == Some(si) {
                refs.extend(c.targets.iter());
            }
        }
        for name in refs {
            if is_lk(name.as_str()) {
                continue;
            }
            match r.resolve(objs, oi, name.as_str()) {
                Some((oj, sj)) => {
                    let t = &objs[oj];
                    if let Some(sk) = section_index(t, &t.symbols[sj].section) {
                        work.push((oj, sk));
                    }
                }
                None => bad.push(defect(&o.unit, name.as_str(), "undefined symbol")),
            }
        }
    }
    if bad.is_empty() { Ok(r) } else { Err(bad) }
}

/// The value a reference to `name` from object `oi` receives, and whether it names a function.
fn value_of(
    input: &LinkInput<'_>,
    reach: &Reach,
    lay: &Lay,
    oi: usize,
    name: &str,
) -> Option<(u64, bool)> {
    if is_lk(name) {
        return lay.lk_value(name).map(|v| (v, false));
    }
    let (oj, sj) = reach.resolve(input.objs, oi, name)?;
    let v = *lay.sym_addr.get(&(oj, sj))?;
    let is_fn = input.objs[oj].symbols[sj].kind == SymKind::Fn;
    Some((if is_fn { v | 1 } else { v }, is_fn))
}

/// The bytes of every placed section, relocated (29.5.7 relocation kinds), as image chunks.
#[allow(clippy::too_many_lines)]
pub(crate) fn relocate(
    input: &LinkInput<'_>,
    reach: &Reach,
    lay: &Lay,
) -> Result<Placed, Vec<Diagnostic>> {
    let mut bad = Vec::new();
    // (obj, section) -> relocated bytes.
    let mut bytes: BTreeMap<(usize, usize), Vec<u8>> = BTreeMap::new();
    for (oi, o) in input.objs.iter().enumerate() {
        for (si, s) in o.sections.iter().enumerate() {
            if !reach.reached[oi][si] {
                continue;
            }
            match (&s.contents, s.kind) {
                (SectionContents::Bytes(b), _) => {
                    bytes.insert((oi, si), b.clone());
                }
                (SectionContents::Size(_), SectionKind::Bss | SectionKind::Noinit) => {}
                (SectionContents::Size(_), k) => bad.push(defect(
                    &o.unit,
                    s.name.as_str(),
                    format!("a {k:?} section has a size and no bytes"),
                )),
            }
        }
        for x in &o.relocs {
            let Some(si) = section_index(o, &x.section) else {
                bad.push(defect(
                    &o.unit,
                    x.symbol.as_str(),
                    format!(
                        "relocation in section {}, which the object lacks",
                        x.section
                    ),
                ));
                continue;
            };
            if !reach.reached[oi][si] {
                continue;
            }
            let Some(buf) = bytes.get_mut(&(oi, si)) else {
                bad.push(defect(
                    &o.unit,
                    x.symbol.as_str(),
                    format!("relocation in section {}, which has no bytes", x.section),
                ));
                continue;
            };
            let Some((value, is_fn)) = value_of(input, reach, lay, oi, x.symbol.as_str()) else {
                bad.push(defect(&o.unit, x.symbol.as_str(), "undefined symbol"));
                continue;
            };
            let at = usize::try_from(x.offset).unwrap_or(usize::MAX);
            if at.checked_add(4).is_none_or(|end| end > buf.len()) {
                bad.push(defect(
                    &o.unit,
                    x.symbol.as_str(),
                    format!(
                        "relocation at {} {} lies outside the section",
                        x.section, x.offset
                    ),
                ));
                continue;
            }
            match x.kind.as_str() {
                "abs32" => {
                    let v = i128::from(value) + i128::from(x.addend);
                    match u32::try_from(v) {
                        Ok(w) => buf[at..at + 4].copy_from_slice(&w.to_le_bytes()),
                        Err(_) => bad.push(defect(
                            &o.unit,
                            x.symbol.as_str(),
                            format!("abs32 value {v} does not fit 32 bits"),
                        )),
                    }
                }
                "bl" => {
                    if !is_fn {
                        bad.push(defect(
                            &o.unit,
                            x.symbol.as_str(),
                            "a bl relocation names no function",
                        ));
                        continue;
                    }
                    let p = lay.sec_addr[oi][si].expect("a reached section is placed") + x.offset;
                    let d = i128::from(value & !1) + i128::from(x.addend) - i128::from(p + 4);
                    let i = McInstr {
                        row: Symbol::new("bl"),
                        operands: [(
                            Symbol::new("imm24"),
                            i64::try_from(d / 2).unwrap_or(i64::MAX),
                        )]
                        .into_iter()
                        .collect(),
                    };
                    match (d % 2, encode(input.table, &i)) {
                        (0, Ok(w)) => {
                            buf[at..at + 2].copy_from_slice(&w[0].to_le_bytes());
                            buf[at + 2..at + 4].copy_from_slice(&w[1].to_le_bytes());
                        }
                        _ => bad.push(defect(
                            &o.unit,
                            x.symbol.as_str(),
                            format!(
                                "bl at {p:#010x} needs a veneer (offset {d} odd or out of \
                                 range); veneers are stage S3 (LK5)"
                            ),
                        )),
                    }
                }
                other => bad.push(defect(
                    &o.unit,
                    x.symbol.as_str(),
                    format!("relocation kind {other} is not a kind of the table (OB5)"),
                )),
            }
        }
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut chunks = Vec::new();
    let mut data: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
    for ((oi, si), b) in bytes {
        let s = &input.objs[oi].sections[si];
        let addr = lay.sec_addr[oi][si].expect("a reached section is placed");
        match s.kind {
            SectionKind::Data => {
                // The load image of a data extent is the whole extent, its pad bytes zero.
                let r = lay.run_region[oi][si].expect("placed");
                let x = lay.extent(r, SectionKind::Data);
                let img = data
                    .entry(r)
                    .or_insert_with(|| vec![0; usize::try_from(x.hi - x.lo).expect("size")]);
                let at = usize::try_from(addr - x.lo).expect("inside the extent");
                img[at..at + b.len()].copy_from_slice(&b);
            }
            SectionKind::Bss | SectionKind::Noinit => {}
            k => chunks.push(Chunk {
                addr,
                bytes: b,
                exec: k == SectionKind::Code,
                vectors: k == SectionKind::Vectors,
            }),
        }
    }
    for (r, img) in data {
        let x = lay.extent(r, SectionKind::Data);
        chunks.push(Chunk {
            addr: x.load.expect("a data extent has a load address"),
            bytes: img,
            exec: false,
            vectors: false,
        });
    }
    Ok(Placed { chunks })
}

fn data_kind(k: DataKind) -> Option<SectionKind> {
    match k {
        DataKind::Data => Some(SectionKind::Data),
        DataKind::Bss => Some(SectionKind::Bss),
        DataKind::Noinit => Some(SectionKind::Noinit),
        DataKind::Rodata => None,
    }
}

/// The annotation (29.5.3): every array in ascending `addr`.
#[allow(clippy::too_many_lines)]
pub(crate) fn annotate(
    input: &LinkInput<'_>,
    reach: &Reach,
    lay: &Lay,
    elf: &[u8],
) -> Result<Annotation, Vec<Diagnostic>> {
    let mut bad = Vec::new();
    let mut a = Annotation {
        image: regolith_hash::sha256(elf),
        functions: Vec::new(),
        blocks: Vec::new(),
        calls: Vec::new(),
        windows: Vec::new(),
        contracts: Vec::new(),
        lines: Vec::new(),
    };
    for (oi, o) in input.objs.iter().enumerate() {
        // The byte address of offset 0 of a function's section, when the function is placed.
        let base = |func: &Symbol| -> Option<u64> {
            let (si, _) = fn_section(o, func)?;
            lay.sec_addr[oi][si].filter(|_| reach.reached[oi][si])
        };
        let frames: BTreeMap<&Symbol, u64> = o.frames.iter().map(|f| (&f.func, f.bytes)).collect();
        for (sj, s) in o.symbols.iter().enumerate() {
            if s.kind != SymKind::Fn {
                continue;
            }
            let Some(&addr) = lay.sym_addr.get(&(oi, sj)) else {
                continue;
            };
            a.functions.push(AnnFn {
                symbol: s.name.clone(),
                addr,
                size: s.size,
                frame_bytes: frames.get(&s.name).copied().unwrap_or(0),
                context: o.context.clone(),
                provenance: o.provenance.clone(),
            });
        }
        for b in &o.block_map {
            let Some(at) = base(&b.func) else { continue };
            let bound = match &b.bound {
                None => None,
                Some(BoundKind::Count(n)) => Some(AnnBound::Count(*n)),
                Some(BoundKind::Unbounded) => Some(AnnBound::Unbounded),
                Some(BoundKind::Extent { region, kind, step }) => {
                    let x = lay.named_extent(region, data_kind(*kind));
                    match x {
                        Some(x) if *step > 0 => Some(AnnBound::Count((x.hi - x.lo) / step)),
                        _ => {
                            bad.push(defect(
                                &o.unit,
                                b.func.as_str(),
                                format!("bound extent {region}.{kind:?} {step} names no extent"),
                            ));
                            None
                        }
                    }
                }
            };
            a.blocks.push(AnnBlock {
                func: b.func.clone(),
                kind: match b.kind {
                    RowKind::Block => AnnRowKind::Block,
                    RowKind::Pool => AnnRowKind::Pool,
                    RowKind::Pad => AnnRowKind::Pad,
                },
                addr: at + b.offset,
                size: b.size,
                end: b.end,
                bound,
            });
        }
        for c in &o.calls {
            if let Some(at) = base(&c.func) {
                a.calls.push(AnnCall {
                    addr: at + c.offset,
                    targets: c.targets.clone(),
                });
            }
        }
        for w in &o.windows {
            if let Some(at) = base(&w.func) {
                a.windows.push(AnnWindow {
                    id: w.id,
                    kind: w.kind,
                    addr_lo: at + w.offset_lo,
                    addr_hi: at + w.offset_hi,
                });
            }
        }
        for c in &o.contracts {
            if let Some(at) = base(&c.func) {
                a.contracts.push(AnnContract {
                    addr: at + c.offset,
                    row: c.row.clone(),
                });
            }
        }
        for l in &o.lines {
            if let Some(at) = base(&l.func) {
                a.lines.push(AnnLine {
                    addr: at + l.offset,
                    span: l.span.clone(),
                });
            }
        }
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    // Stable sorts: rows at one address keep unit then record order.
    a.functions.sort_by_key(|f| f.addr);
    a.blocks.sort_by_key(|b| b.addr);
    a.calls.sort_by_key(|c| c.addr);
    a.windows.sort_by_key(|w| w.addr_lo);
    a.contracts.sort_by_key(|c| c.addr);
    a.lines.sort_by_key(|l| l.addr);
    Ok(a)
}
