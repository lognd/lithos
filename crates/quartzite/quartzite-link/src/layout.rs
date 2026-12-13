//! Layout (LK3, LK4, LK8): sections to addresses, region by region, and the linker-defined extents.
//!
//! Inside a region: `vectors code rodata`, then the load images of the `data` extents this region
//! holds (`[place] data_load`), then `data bss noinit`; inside a kind, unit order then declaration
//! order. Never a name.

use std::collections::{BTreeMap, BTreeSet};

use quartzite_lir::{AddressMap, BoundKind, Extent, SectionKind, Symbol};
use quartzite_obj::{Binding, Obj, SymKind};
use regolith_diag::Diagnostic;

use crate::resolve::{Reach, fn_section, is_lk, section_size};
use crate::{LinkInput, diag};

/// `extent_align` of the Thumb profile (LK8).
const EXTENT_ALIGN: u64 = 4;

const RUN_KINDS: [SectionKind; 3] = [SectionKind::Data, SectionKind::Bss, SectionKind::Noinit];
const FLASH_KINDS: [SectionKind; 3] =
    [SectionKind::Vectors, SectionKind::Code, SectionKind::Rodata];

fn kind_key(k: SectionKind) -> &'static str {
    match k {
        SectionKind::Vectors => "vectors",
        SectionKind::Code => "code",
        SectionKind::Rodata => "rodata",
        SectionKind::Data => "data",
        SectionKind::Bss => "bss",
        SectionKind::Noinit => "noinit",
    }
}

fn align_up(x: u64, a: u64) -> u64 {
    let a = a.max(1);
    x.div_ceil(a) * a
}

/// Where everything went.
pub(crate) struct Lay {
    /// `[obj][section]`: the run address of a placed section.
    pub sec_addr: Vec<Vec<Option<u64>>>,
    /// `[obj][section]`: the region a placed section runs in.
    pub run_region: Vec<Vec<Option<usize>>>,
    /// `(obj, symbol)`: the byte address of a placed symbol.
    pub sym_addr: BTreeMap<(usize, usize), u64>,
    /// Every `(region, kind)` extent of `data bss noinit`, empty ones included.
    ext: BTreeMap<(usize, SectionKind), Extent>,
    region_names: Vec<Symbol>,
    /// The address map the link returns.
    pub map: AddressMap,
}

impl Lay {
    /// The extent of `(region, kind)`.
    pub(crate) fn extent(&self, r: usize, k: SectionKind) -> Extent {
        self.ext[&(r, k)]
    }

    /// The extent `<region>.<kind>`, when both name one.
    pub(crate) fn named_extent(&self, region: &Symbol, k: Option<SectionKind>) -> Option<Extent> {
        let r = self.region_names.iter().position(|n| n == region)?;
        self.ext.get(&(r, k?)).copied()
    }

    /// The value of a linker-defined name (LK8).
    pub(crate) fn lk_value(&self, name: &str) -> Option<u64> {
        let rest = name.strip_prefix("__lk.")?;
        match rest {
            "stack.lo" => return Some(self.map.stack.lo),
            "stack.hi" => return Some(self.map.stack.hi),
            _ => {}
        }
        let (rest, field) = rest.rsplit_once('.')?;
        let (region, kind) = rest.rsplit_once('.')?;
        let k = match kind {
            "data" => SectionKind::Data,
            "bss" => SectionKind::Bss,
            "noinit" => SectionKind::Noinit,
            _ => return None,
        };
        let x = self.named_extent(&Symbol::new(region), Some(k))?;
        match field {
            "lo" => Some(x.lo),
            "hi" => Some(x.hi),
            "load" => x.load,
            _ => None,
        }
    }
}

/// The region a placement means: a `[place]` key (the kind for `default`, else the class word),
/// else a region of that name (29.5.7 Region table).
fn region_for(input: &LinkInput<'_>, place: &Symbol, key: &str) -> Option<usize> {
    let regions = &input.regions.regions;
    let want = if place.as_str() == "default" {
        Symbol::new(key)
    } else {
        place.clone()
    };
    let name = input.regions.place.get(&want).unwrap_or(&want);
    regions.iter().position(|r| &r.name == name)
}

/// Q88002: two regions of one space overlap.
fn check_overlap(input: &LinkInput<'_>) -> Vec<Diagnostic> {
    let rs = &input.regions.regions;
    let mut bad = Vec::new();
    for (i, a) in rs.iter().enumerate() {
        if a.lo > a.hi {
            bad.push(
                diag("Q88002")
                    .arg("region", a.name.as_str())
                    .reason("lo is above hi"),
            );
        }
        for b in &rs[i + 1..] {
            if a.space == b.space && a.lo < b.hi && b.lo < a.hi {
                bad.push(
                    diag("Q88002")
                        .arg("region", a.name.as_str())
                        .arg("other", b.name.as_str()),
                );
            }
        }
    }
    bad
}

/// The relative layout of the `data` sections that run in one region: `(obj, section, offset)`,
/// the extent's alignment and size. The extent start is aligned to every section's alignment, so
/// the offsets do not depend on where the extent lands.
struct DataPlan {
    items: Vec<(usize, usize, u64)>,
    align: u64,
    size: u64,
}

/// LK3, LK4, LK8.
#[allow(clippy::too_many_lines)]
pub(crate) fn lay_out(input: &LinkInput<'_>, reach: &Reach) -> Result<Lay, Vec<Diagnostic>> {
    let objs = input.objs;
    let rs = &input.regions.regions;
    let mut bad = check_overlap(input);

    // Run region of each placed section.
    let mut run_region: Vec<Vec<Option<usize>>> =
        objs.iter().map(|o| vec![None; o.sections.len()]).collect();
    for (oi, o) in objs.iter().enumerate() {
        for (si, s) in o.sections.iter().enumerate() {
            if !reach.reached[oi][si] {
                continue;
            }
            match region_for(input, &s.place, kind_key(s.kind)) {
                Some(r) => {
                    if s.kind == SectionKind::Code
                        && !rs[r].caps.iter().any(|c| c.as_str().contains('x'))
                    {
                        bad.push(
                            diag("Q88007")
                                .arg("function", s.name.as_str())
                                .arg("region", rs[r].name.as_str()),
                        );
                    }
                    run_region[oi][si] = Some(r);
                }
                None => bad.push(
                    diag("Q88001")
                        .arg("section", s.name.as_str())
                        .arg("place", s.place.as_str()),
                ),
            }
        }
    }
    let has_data = run_region.iter().enumerate().any(|(oi, v)| {
        v.iter()
            .enumerate()
            .any(|(si, r)| r.is_some() && objs[oi].sections[si].kind == SectionKind::Data)
    });
    let load_region = region_for(input, &Symbol::new("default"), "data_load");
    if has_data && load_region.is_none() {
        bad.push(diag("Q88001").arg("place", "data_load"));
    }
    let stack_region = rs.iter().position(|r| r.name == input.regions.stack_region);
    if stack_region.is_none() {
        bad.push(diag("Q88001").arg("place", input.regions.stack_region.as_str()));
    }
    if !bad.is_empty() {
        return Err(bad);
    }

    // Sections of one kind running in one region, unit then declaration order.
    let of = |r: usize, k: SectionKind| -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        for (oi, o) in objs.iter().enumerate() {
            for (si, s) in o.sections.iter().enumerate() {
                if s.kind == k && run_region[oi][si] == Some(r) {
                    v.push((oi, si));
                }
            }
        }
        v
    };
    let plans: Vec<DataPlan> = (0..rs.len())
        .map(|r| {
            let mut cur = 0;
            let mut align = EXTENT_ALIGN;
            let mut items = Vec::new();
            for (oi, si) in of(r, SectionKind::Data) {
                let s = &objs[oi].sections[si];
                align = align.max(s.align);
                cur = align_up(cur, s.align);
                items.push((oi, si, cur));
                cur += section_size(s);
            }
            DataPlan {
                items,
                align,
                size: align_up(cur, EXTENT_ALIGN),
            }
        })
        .collect();

    // The stack (LK8): at the top of its region, or at the fixed range of `stack_top` (N14-Q260).
    let sr = stack_region.expect("checked above");
    let size = input.regions.stack_size;
    let top = input.regions.stack_top.unwrap_or(rs[sr].hi);
    let stack = Extent {
        lo: top.saturating_sub(size),
        hi: top,
        load: None,
    };
    let stack_fits = size <= top && rs[sr].lo <= stack.lo && stack.hi <= rs[sr].hi;

    let mut sec_addr: Vec<Vec<Option<u64>>> =
        objs.iter().map(|o| vec![None; o.sections.len()]).collect();
    let mut ext: BTreeMap<(usize, SectionKind), Extent> = BTreeMap::new();
    let mut load_at: BTreeMap<usize, u64> = BTreeMap::new();
    // Per region: the end of what lies below the stack (or of everything) and the end of what
    // lies above it, where a fixed stack leaves room above.
    let mut ends: Vec<(u64, Option<u64>)> = Vec::with_capacity(rs.len());
    for (r, region) in rs.iter().enumerate() {
        let mut cur = region.lo;
        let place = |sec_addr: &mut Vec<Vec<Option<u64>>>, cur: &mut u64, oi: usize, si: usize| {
            let s = &objs[oi].sections[si];
            *cur = align_up(*cur, s.align);
            sec_addr[oi][si] = Some(*cur);
            *cur += section_size(s);
        };
        for k in FLASH_KINDS {
            for (oi, si) in of(r, k) {
                place(&mut sec_addr, &mut cur, oi, si);
            }
        }
        if load_region == Some(r) {
            for (d, plan) in plans.iter().enumerate() {
                cur = align_up(cur, plan.align);
                load_at.insert(d, cur);
                cur += plan.size;
            }
        }
        let below = cur;
        let mut run = |sec_addr: &mut Vec<Vec<Option<u64>>>, mut cur: u64| {
            for k in RUN_KINDS {
                cur = align_up(cur, EXTENT_ALIGN);
                if k == SectionKind::Data {
                    cur = align_up(cur, plans[r].align);
                }
                let lo = cur;
                if k == SectionKind::Data {
                    for &(oi, si, off) in &plans[r].items {
                        sec_addr[oi][si] = Some(lo + off);
                    }
                    cur = lo + plans[r].size;
                } else {
                    for (oi, si) in of(r, k) {
                        place(sec_addr, &mut cur, oi, si);
                    }
                    cur = align_up(cur, EXTENT_ALIGN);
                }
                ext.insert(
                    (r, k),
                    Extent {
                        lo,
                        hi: cur,
                        load: None,
                    },
                );
            }
            cur
        };
        let end = run(&mut sec_addr, below);
        // A fixed stack with room above it: the run kinds that do not fit below go above, whole.
        if r == sr
            && input.regions.stack_top.is_some()
            && end > stack.lo
            && below <= stack.lo
            && stack.hi < region.hi
        {
            let above = run(&mut sec_addr, stack.hi);
            ends.push((below, Some(above)));
        } else {
            ends.push((end, None));
        }
    }
    for ((r, k), x) in &mut ext {
        if *k == SectionKind::Data {
            x.load = Some(load_at.get(r).copied().unwrap_or(x.lo));
        }
    }

    // Capacity (LK3): below the stack, and above a fixed stack.
    for (r, region) in rs.iter().enumerate() {
        let (low, high) = ends[r];
        let fits = if r == sr {
            stack_fits && low <= stack.lo && high.is_none_or(|h| h <= region.hi)
        } else {
            low <= region.hi
        };
        if !fits {
            let used = low - region.lo + high.map_or(0, |h| h - stack.hi);
            let need = used + if r == sr { size } else { 0 };
            bad.push(
                diag("Q88003")
                    .arg("region", region.name.as_str())
                    .arg("need", need.to_string())
                    .arg("have", (region.hi - region.lo).to_string()),
            );
        }
    }
    if !bad.is_empty() {
        return Err(bad);
    }

    // Symbols: byte addresses, and the map's address values.
    let thumb = input.table.name().as_str() == "thumb";
    let mut sym_addr = BTreeMap::new();
    let mut symbols: BTreeMap<Symbol, u64> = BTreeMap::new();
    let mut locals: Vec<(Symbol, u64)> = Vec::new();
    for (oi, o) in objs.iter().enumerate() {
        for (sj, s) in o.symbols.iter().enumerate() {
            let Some(si) = o.sections.iter().position(|x| x.name == s.section) else {
                continue;
            };
            let Some(base) = sec_addr[oi][si] else {
                continue;
            };
            let addr = base + s.offset;
            sym_addr.insert((oi, sj), addr);
            let value = if thumb && s.kind == SymKind::Fn {
                addr | 1
            } else {
                addr
            };
            if s.binding == Binding::Local {
                locals.push((s.name.clone(), value));
            } else if reach.resolve(objs, oi, s.name.as_str()) == Some((oi, sj)) {
                symbols.insert(s.name.clone(), value);
            }
        }
    }
    for (n, v) in locals {
        symbols.entry(n).or_insert(v);
    }

    // Extents the map lists: those holding a section, and those a placed unit names (LK8).
    let mut listed: BTreeSet<(usize, SectionKind)> = BTreeSet::new();
    for (oi, v) in run_region.iter().enumerate() {
        for (si, r) in v.iter().enumerate() {
            let k = objs[oi].sections[si].kind;
            if let Some(r) = r
                && RUN_KINDS.contains(&k)
            {
                listed.insert((*r, k));
            }
        }
    }
    let region_names: Vec<Symbol> = rs.iter().map(|r| r.name.clone()).collect();
    for name in named_extents(objs, reach) {
        let (region, kind) = name;
        if let Some(r) = region_names.iter().position(|n| *n == region) {
            listed.insert((r, kind));
        }
    }
    let extents = listed
        .iter()
        .map(|&(r, k)| ((region_names[r].clone(), k), ext[&(r, k)]))
        .collect();

    Ok(Lay {
        sec_addr,
        run_region,
        sym_addr,
        ext,
        region_names,
        map: AddressMap {
            symbols,
            stack,
            extents,
        },
    })
}

/// `(region, kind)` of every extent a placed section names: a linker-defined symbol of a relocation,
/// or a `bound .. extent` row.
fn named_extents(objs: &[Obj], reach: &Reach) -> Vec<(Symbol, SectionKind)> {
    let mut out = Vec::new();
    let kind = |k: &str| match k {
        "data" => Some(SectionKind::Data),
        "bss" => Some(SectionKind::Bss),
        "noinit" => Some(SectionKind::Noinit),
        _ => None,
    };
    for (oi, o) in objs.iter().enumerate() {
        for x in &o.relocs {
            let placed = o
                .sections
                .iter()
                .position(|s| s.name == x.section)
                .is_some_and(|si| reach.reached[oi][si]);
            if !placed || !is_lk(x.symbol.as_str()) {
                continue;
            }
            let Some((rest, _field)) = x.symbol.as_str()["__lk.".len()..].rsplit_once('.') else {
                continue;
            };
            if let Some((region, k)) = rest.rsplit_once('.')
                && let Some(k) = kind(k)
            {
                out.push((Symbol::new(region), k));
            }
        }
        for b in &o.block_map {
            let placed = fn_section(o, &b.func).is_some_and(|(si, _)| reach.reached[oi][si]);
            if let (
                true,
                Some(BoundKind::Extent {
                    region, kind: k, ..
                }),
            ) = (placed, &b.bound)
            {
                let sk = match k {
                    quartzite_lir::DataKind::Data => SectionKind::Data,
                    quartzite_lir::DataKind::Bss => SectionKind::Bss,
                    quartzite_lir::DataKind::Noinit => SectionKind::Noinit,
                    quartzite_lir::DataKind::Rodata => continue,
                };
                out.push((region.clone(), sk));
            }
        }
    }
    out
}
