//! Stage 9, AN8 to AN11 (quartzite 29.5.3; decisions N14-L522, N14-L523): the vector table, the reset
//! path, the segments and the RAM extents of one image.
//!
//! Static checks from the image bytes, the annotation and the facts of the build (the region table,
//! the address map, the build plan of the startup unit). No world and no emulator. A defect of these
//! rules is a defect of the tool chain (N14-L522): this file adds no diagnostic code.
//!
//! What is read and what is trusted. Read from the image: the table words, the segment headers, the
//! reset function's decoded control-flow graph, and the pool words its instructions load. Taken
//! from the build (the facts): the region table, the extents of the address map, the names the plan
//! gives the reset function, `early`, `entry` and the handlers. Not followed: a value that is not a
//! constant of the straight-line code of one block (the load-before-init scan of AN9 forgets every
//! register at an instruction it has no rule for, see `Eff`).
#![allow(clippy::many_single_char_names)] // address and word arithmetic: a, b, k, n, w

use super::{
    An8, An9, An10, An11, AnnBlock, AnnRowKind, Annotation, Eff, Flow, Image, ImageFacts, Ins,
    Rows, Seg, VerifyDefect, rd32, successors,
};
use quartzite_lir::{Extent, SectionKind, Symbol};
use quartzite_obj::AnnBound;
use std::collections::{BTreeMap, BTreeSet};

/// What the checks read.
pub(super) struct Cx<'a> {
    pub img: &'a Image<'a>,
    pub ann: &'a Annotation,
    pub rows: &'a Rows<'a>,
    pub decoded: &'a BTreeMap<(&'a Symbol, u64), Vec<Ins>>,
    pub bad_fns: &'a BTreeSet<&'a Symbol>,
    pub shape_bad: &'a BTreeSet<&'a Symbol>,
    pub facts: &'a ImageFacts,
}

/// AN8 to AN11, in that order; the defects and the number of checks that ran.
pub(super) fn check(cx: &Cx<'_>) -> (Vec<VerifyDefect>, u32) {
    let mut out = Vec::new();
    let mut n = 0;
    an8(cx, &mut out, &mut n);
    an9(cx, &mut out, &mut n);
    an10(cx, &mut out, &mut n);
    an11(cx, &mut out, &mut n);
    (out, n)
}

fn word_of(cx: &Cx<'_>, seg: &Seg, k: usize) -> Option<u32> {
    rd32(cx.img.bytes, seg.off.checked_add(4 * k)?)
}

fn unchecked(cx: &Cx<'_>, name: &str) -> bool {
    cx.facts.unchecked.iter().any(|u| u == name)
}

// ---------------------------------------------------------------------------------------------
// AN8: the vector table.

fn an8(cx: &Cx<'_>, out: &mut Vec<VerifyDefect>, n: &mut u32) {
    let f = cx.facts;
    // The `vectors` segment is the first program header (29.5.7 Image form).
    let Some(seg) = cx.img.segs.first() else {
        return;
    };
    let words = 1 + f.vectors.len();
    let size = 4 * words as u64;
    let table = |word: Option<u32>, why: An8| VerifyDefect::AN8 { word, why };
    *n += 1;
    if seg.len < size {
        out.push(table(None, An8::TableShort));
        return;
    }
    // Alignment of Q82102: the table size rounded up to a power of two, at least 128 bytes.
    *n += 1;
    if !seg.va.is_multiple_of(size.next_power_of_two().max(128)) {
        out.push(table(None, An8::TableMisaligned));
    }
    if let Some(boot) = f.boot_fetch {
        *n += 1;
        if seg.va != boot {
            out.push(table(None, An8::TableMisplaced));
        }
    }
    let word = |k: usize| word_of(cx, seg, k);

    // Word 0: `__lk.stack.hi`, in or at the end of a RAM region.
    *n += 1;
    let hi = f.map.stack.hi;
    let in_ram = f.regions.iter().any(|r| r.ram && r.lo < hi && hi <= r.hi);
    if word(0).map(u64::from) != Some(hi) || !in_ram {
        out.push(table(Some(0), An8::StackWord));
    }

    // Word 1: the first `block` row of the reset function, bit 0 set.
    *n += 1;
    let reset = f.vectors.first().and_then(Option::as_ref);
    let first_row = reset.and_then(|r| {
        cx.ann
            .blocks
            .iter()
            .filter(|b| b.kind == AnnRowKind::Block && &b.func == r)
            .map(|b| b.addr)
            .min()
    });
    let reset_ok = match (word(1), first_row) {
        (Some(w), Some(a)) => w & 1 == 1 && u64::from(w & !1) == a,
        _ => false,
    };
    if !reset_ok {
        out.push(table(Some(1), An8::ResetWord));
    }

    // Every other word.
    for (i, slot) in f.vectors.iter().enumerate().skip(1) {
        *n += 1;
        let k = i + 1;
        let w = word(k).unwrap_or(0);
        let k32 = u32::try_from(k).unwrap_or(u32::MAX);
        match slot {
            None if w == 0 => {
                // NMI and HardFault (words 2 and 3) are never zero.
                if k == 2 || k == 3 {
                    out.push(table(Some(k32), An8::FaultWordZero));
                } else if !unchecked(cx, "unbound_vector_trap") {
                    out.push(table(Some(k32), An8::ZeroWord));
                }
            }
            None => out.push(table(Some(k32), An8::UnnamedWord)),
            Some(h) => {
                let is_root = cx
                    .rows
                    .fn_by_name
                    .get(h)
                    .is_some_and(|row| w & 1 == 1 && u64::from(w & !1) == row.addr);
                if !is_root {
                    out.push(table(Some(k32), An8::HandlerWord));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// AN9: the reset path.

/// One thing the reset function does, in address order of the blocks that hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Event {
    /// A call of a function (by name), at an address.
    Call(Symbol),
    /// A loop header with its `bound` row.
    Loop(AnnBound),
}

fn blocks_of<'a>(cx: &Cx<'a>, func: &Symbol) -> Vec<&'a AnnBlock> {
    let mut v: Vec<&AnnBlock> = cx
        .ann
        .blocks
        .iter()
        .filter(|b| b.kind == AnnRowKind::Block && &b.func == func)
        .collect();
    v.sort_by_key(|b| b.addr);
    v
}

fn ins_of<'a>(cx: &Cx<'a>, b: &'a AnnBlock) -> &'a [Ins] {
    cx.decoded
        .get(&(&b.func, b.addr))
        .map_or(&[][..], Vec::as_slice)
}

/// The blocks of `func` reachable from `entry`, never entering `stop`.
fn reachable<'a>(
    cx: &Cx<'a>,
    func: &Symbol,
    entry: u64,
    stop: Option<u64>,
) -> Vec<(&'a AnnBlock, &'a [Ins])> {
    let blocks: BTreeMap<u64, &AnnBlock> = blocks_of(cx, func)
        .into_iter()
        .map(|b| (b.addr, b))
        .collect();
    let mut seen = BTreeSet::new();
    let mut todo = vec![entry];
    while let Some(a) = todo.pop() {
        if Some(a) == stop || !seen.insert(a) {
            continue;
        }
        if let Some(b) = blocks.get(&a) {
            todo.extend(successors(b, ins_of(cx, b)));
        }
    }
    seen.into_iter()
        .filter_map(|a| blocks.get(&a).map(|&b| (b, ins_of(cx, b))))
        .collect()
}

fn callee_of(cx: &Cx<'_>, target: u64) -> Option<Symbol> {
    cx.ann
        .functions
        .iter()
        .find(|f| f.addr == target)
        .map(|f| f.symbol.clone())
}

fn extent_words(cx: &Cx<'_>, copy: bool, region: &Symbol) -> Option<u64> {
    let kind = if copy {
        SectionKind::Data
    } else {
        SectionKind::Bss
    };
    let x = cx.facts.map.extents.get(&(region.clone(), kind))?;
    Some((x.hi - x.lo) / cx.facts.extent_align.max(1))
}

#[allow(clippy::too_many_lines)] // the steps of 29.5.3 AN9 in order
fn an9(cx: &Cx<'_>, out: &mut Vec<VerifyDefect>, n: &mut u32) {
    let f = cx.facts;
    let Some(reset) = f.vectors.first().and_then(Option::as_ref) else {
        return;
    };
    // Without a control-flow graph the rule has no path to read.
    if cx.bad_fns.contains(reset) || cx.shape_bad.contains(reset) {
        return;
    }
    let defect = |addr: u64, why: An9| VerifyDefect::AN9 { addr, why };
    let Some(rf) = cx.rows.fn_by_name.get(reset) else {
        *n += 1;
        out.push(defect(0, An9::NoResetFunction));
        return;
    };
    let graph = reachable(cx, reset, rf.addr, None);

    // The events, in address order of their blocks.
    let mut events: Vec<(u64, Event)> = Vec::new();
    for (b, ins) in &graph {
        if let Some(bound) = b.bound {
            events.push((b.addr, Event::Loop(bound)));
        }
        for i in *ins {
            if let Flow::Call { target: Some(t) } = i.flow
                && let Some(name) = callee_of(cx, t)
                && f.park.as_ref() != Some(&name)
            {
                events.push((i.addr, Event::Call(name)));
            }
        }
    }
    let mut next = events.iter().peekable();

    // The `early` call.
    if let Some(early) = &f.early {
        *n += 1;
        match next.peek() {
            Some((_, Event::Call(c))) if c == early => {
                next.next();
            }
            _ => out.push(defect(rf.addr, An9::EarlyMissing)),
        }
    }
    // The init loops, in the order of the plan.
    let mut first_loop: Option<u64> = None;
    let mut init_ok = true;
    for step in &f.init {
        *n += 1;
        match next.peek() {
            Some((a, Event::Loop(AnnBound::Count(c)))) => {
                first_loop.get_or_insert(*a);
                if Some(*c) != extent_words(cx, step.copy, &step.region) {
                    out.push(defect(*a, An9::InitBound));
                }
                next.next();
            }
            other => {
                out.push(defect(other.map_or(rf.addr, |e| e.0), An9::InitLoops));
                init_ok = false;
                break;
            }
        }
    }
    // The one call of `entry`, after the init loops; no further loop of a bound before it.
    if init_ok {
        *n += 1;
        match next.peek() {
            Some((_, Event::Call(c))) if c == &f.entry => {
                next.next();
            }
            Some((a, Event::Loop(AnnBound::Count(_)))) => out.push(defect(*a, An9::InitLoops)),
            other => out.push(defect(other.map_or(rf.addr, |e| e.0), An9::EntryMissing)),
        }
        // The idle loop.
        *n += 1;
        if !matches!(next.peek(), Some((_, Event::Loop(AnnBound::Unbounded)))) {
            out.push(defect(
                next.peek().map_or(rf.addr, |e| e.0),
                An9::IdleMissing,
            ));
        }
    }

    // No load from a `data`, `bss` or `noinit` extent before the first init loop (the static
    // counterpart of LI6); the callees of those blocks, `early` among them, are read as well.
    let Some(stop) = first_loop else {
        return;
    };
    *n += 1;
    let extents: Vec<Extent> = f
        .map
        .extents
        .iter()
        .filter(|((_, k), x)| {
            matches!(
                k,
                SectionKind::Data | SectionKind::Bss | SectionKind::Noinit
            ) && x.hi > x.lo
        })
        .map(|(_, x)| *x)
        .collect();
    let mut loads: BTreeSet<u64> = BTreeSet::new();
    let mut unknown: BTreeSet<u64> = BTreeSet::new();
    let mut seen_fns: BTreeSet<Symbol> = BTreeSet::from([reset.clone()]);
    let mut work: Vec<(Symbol, u64, Option<u64>)> = vec![(reset.clone(), rf.addr, Some(stop))];
    while let Some((func, entry, stop)) = work.pop() {
        for (_, ins) in reachable(cx, &func, entry, stop) {
            scan_block(cx, ins, &extents, &mut loads, &mut unknown);
            for i in ins {
                if let Flow::Call { target: Some(t) } = i.flow
                    && let Some(callee) = callee_of(cx, t)
                    && seen_fns.insert(callee.clone())
                    && let Some(row) = cx.rows.fn_by_name.get(&callee)
                    && cx.decoded.keys().any(|(fnn, _)| **fnn == callee)
                {
                    work.push((callee, row.addr, None));
                }
            }
        }
    }
    out.extend(loads.into_iter().map(|a| defect(a, An9::LoadBeforeInit)));
    out.extend(unknown.into_iter().map(|a| defect(a, An9::AddressUnknown)));
}

/// The loads of one block whose address is a constant of the block's straight-line code and lies in
/// an extent. A register is a constant after `movs` or a pool load; any instruction without a rule
/// forgets them all.
fn scan_block(
    cx: &Cx<'_>,
    ins: &[Ins],
    extents: &[Extent],
    loads: &mut BTreeSet<u64>,
    unknown: &mut BTreeSet<u64>,
) {
    let mut regs: [Option<u32>; 16] = [None; 16];
    let slot = |r: u8| usize::from(r) & 15;
    // Spilled constants, keyed by sp-relative word slot; dropped when sp moves or a call may write them.
    let mut spill: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for i in ins {
        if matches!(i.flow, Flow::Call { .. }) {
            // The callee may change r0 to r3 and r12 (AAPCS); r4 to r7 survive it.
            for r in [0, 1, 2, 3, 12, 14] {
                regs[r] = None;
            }
            continue;
        }
        match i.eff {
            Eff::Keep => {}
            Eff::Write { mask } => {
                for (r, v) in regs.iter_mut().enumerate() {
                    if mask & (1 << r) != 0 {
                        *v = None;
                    }
                }
            }
            Eff::SpStore { rt, slot: k } => match regs[slot(rt)] {
                Some(v) => {
                    spill.insert(k, v);
                }
                None => {
                    spill.remove(&k);
                }
            },
            Eff::SpLoad { rt, slot: k } => regs[slot(rt)] = spill.get(&k).copied(),
            Eff::SpMove => spill.clear(),
            Eff::PopSp { mask } => {
                spill.clear();
                for (r, v) in regs.iter_mut().enumerate() {
                    if mask & (1 << r) != 0 {
                        *v = None;
                    }
                }
            }
            Eff::Add { rd, rn, rm } => {
                regs[slot(rd)] = match (regs[slot(rn)], regs[slot(rm)]) {
                    (Some(a), Some(b)) => a.checked_add(b),
                    _ => None,
                };
            }
            Eff::MovImm { rd, imm } => regs[slot(rd)] = Some(imm),
            Eff::Pool { rt } => {
                regs[slot(rt)] = match i.flow {
                    Flow::PoolLoad { at } => pool_word(cx, at),
                    _ => None,
                };
            }
            Eff::Load { rt, rn, off, bytes } => {
                if regs[slot(rn)].is_none() {
                    // Not a constant of this block: cannot be decided, so refused (fail closed).
                    unknown.insert(i.addr);
                }
                if let Some(base) = regs[slot(rn)] {
                    let a = u64::from(base) + u64::from(off);
                    if extents
                        .iter()
                        .any(|x| x.lo < a + u64::from(bytes) && a < x.hi)
                    {
                        loads.insert(i.addr);
                    }
                }
                regs[slot(rt)] = None;
            }
            Eff::Other => regs = [None; 16],
        }
    }
}

fn pool_word(cx: &Cx<'_>, at: u64) -> Option<u32> {
    let mut b = [0u8; 4];
    for (k, o) in b.iter_mut().enumerate() {
        *o = cx.img.exec_byte(at.checked_add(k as u64)?)?;
    }
    Some(u32::from_le_bytes(b))
}

// ---------------------------------------------------------------------------------------------
// AN10: the segments.

fn an10(cx: &Cx<'_>, out: &mut Vec<VerifyDefect>, n: &mut u32) {
    let f = cx.facts;
    let defect = |addr: u64, why: An10| VerifyDefect::AN10 { addr, why };
    let mut segs: Vec<&Seg> = cx.img.segs.iter().collect();
    segs.sort_by_key(|s| s.va);
    for s in &segs {
        *n += 1;
        let end = s.va.saturating_add(s.mem);
        match f.regions.iter().find(|r| r.lo <= s.va && end <= r.hi) {
            None => out.push(defect(s.va, An10::NoRegion)),
            Some(r) => {
                *n += 1;
                if s.exec && !r.code {
                    out.push(defect(s.va, An10::ExecOutsideCode));
                }
            }
        }
    }
    for w in segs.windows(2) {
        *n += 1;
        if w[0].va.saturating_add(w[0].mem) > w[1].va {
            out.push(defect(w[1].va, An10::Overlap));
        }
    }
    // The load image of each non-empty `data` extent lies in the `copy(.data, from:)` region.
    let load_region = f.regions.iter().find(|r| r.name == f.data_load);
    for ((_, kind), x) in &f.map.extents {
        if *kind != SectionKind::Data || x.hi <= x.lo {
            continue;
        }
        *n += 1;
        let at = x.load.unwrap_or(x.lo);
        let len = x.hi - x.lo;
        let inside = load_region
            .is_some_and(|r| x.load.is_some() && r.lo <= at && at.saturating_add(len) <= r.hi);
        if !inside {
            out.push(defect(at, An10::DataLoadRegion));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// AN11: the RAM extents.

fn an11(cx: &Cx<'_>, out: &mut Vec<VerifyDefect>, n: &mut u32) {
    let f = cx.facts;
    let align = f.extent_align.max(1);
    let mut items: Vec<(String, Extent)> = f
        .map
        .extents
        .iter()
        .filter(|((_, k), _)| {
            matches!(
                k,
                SectionKind::Data | SectionKind::Bss | SectionKind::Noinit
            )
        })
        .map(|((r, k), x)| (format!("{r}.{}", format!("{k:?}").to_lowercase()), *x))
        .collect();
    items.push(("stack".to_owned(), f.map.stack));
    let mut found: BTreeSet<(String, An11)> = BTreeSet::new();

    for (name, x) in &items {
        *n += 1;
        if !x.lo.is_multiple_of(align) || !x.hi.is_multiple_of(align) {
            found.insert((name.clone(), An11::Misaligned));
        }
        // An empty extent holds nothing and may sit anywhere an extent of its region may.
        *n += 1;
        if x.hi > x.lo
            && !f
                .regions
                .iter()
                .any(|r| r.ram && r.lo <= x.lo && x.hi <= r.hi)
        {
            found.insert((name.clone(), An11::NotInRam));
        }
    }
    for (i, (_, a)) in items.iter().enumerate() {
        for (name, b) in items.iter().skip(i + 1) {
            *n += 1;
            if a.hi > a.lo && b.hi > b.lo && a.lo < b.hi && b.lo < a.hi {
                found.insert((name.clone(), An11::Overlap));
            }
        }
    }
    // The stack figure against the stack extent is `Q98001` (24.3), the only check of it.
    out.extend(
        found
            .into_iter()
            .map(|(extent, why)| VerifyDefect::AN11 { extent, why }),
    );
}
