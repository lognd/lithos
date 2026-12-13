//! `validate_obj`: the validation rules of `Obj@1` (29.5.2 OB1, OB2, OB4, OB5, OB7).

use std::collections::{BTreeMap, BTreeSet};

use quartzite_lir::{LirFn, LirUnit, Op, SectionKind, Symbol, Terminator};
use quartzite_mc::{Decoded, McTable, decode};

use crate::obj::{BlockEnd, Obj, ObjRule, Provenance, RowKind, SectionContents, SymKind};

/// The validation rules of `Obj@1`. OB2 and OB7 need the unit; a foreign import passes `None`.
pub fn validate_obj(o: &Obj, unit: Option<&LirUnit>, table: &McTable) -> Vec<ObjRule> {
    let mut out = BTreeSet::new();
    if o.relocs
        .iter()
        .any(|r| !table.reloc_kinds().contains(&r.kind))
    {
        out.insert(ObjRule::OB5);
    }
    if o.provenance == Provenance::FirstParty {
        if !ob1(o) {
            out.insert(ObjRule::OB1);
        }
        if !ob4(o, table) {
            out.insert(ObjRule::OB4);
        }
    }
    if let Some(u) = unit {
        if !ob2(o, u) {
            out.insert(ObjRule::OB2);
        }
        if !ob7(o, u) {
            out.insert(ObjRule::OB7);
        }
    }
    out.into_iter().collect()
}

/// The section of each function, by its `symbols[]` row of kind `fn`.
fn fn_sections(o: &Obj) -> BTreeMap<&Symbol, &Symbol> {
    o.symbols
        .iter()
        .filter(|s| s.kind == SymKind::Fn)
        .map(|s| (&s.name, &s.section))
        .collect()
}

fn section_bytes<'a>(o: &'a Obj, name: &Symbol) -> Option<&'a [u8]> {
    o.sections
        .iter()
        .find(|s| &s.name == name)
        .and_then(|s| match &s.contents {
            SectionContents::Bytes(b) => Some(b.as_slice()),
            SectionContents::Size(_) => None,
        })
}

fn ob1(o: &Obj) -> bool {
    let fns = fn_sections(o);
    // Every row names a function with a symbol in a code section.
    for r in &o.block_map {
        let Some(sec) = fns.get(&r.func) else {
            return false;
        };
        if !o
            .sections
            .iter()
            .any(|s| &s.name == *sec && s.kind == SectionKind::Code)
        {
            return false;
        }
    }
    for s in o.sections.iter().filter(|s| s.kind == SectionKind::Code) {
        let SectionContents::Bytes(bytes) = &s.contents else {
            return false;
        };
        let mut count = vec![0u32; bytes.len()];
        for r in o
            .block_map
            .iter()
            .filter(|r| fns.get(&r.func) == Some(&&s.name))
        {
            let (Ok(lo), Ok(hi)) = (
                usize::try_from(r.offset),
                usize::try_from(r.offset.saturating_add(r.size)),
            ) else {
                return false;
            };
            if hi > bytes.len() {
                return false;
            }
            for c in &mut count[lo..hi] {
                *c += 1;
            }
        }
        if count.iter().any(|c| *c != 1) {
            return false;
        }
    }
    true
}

fn ob4(o: &Obj, table: &McTable) -> bool {
    let fns = fn_sections(o);
    let mut call_instrs: BTreeSet<(&Symbol, u64)> = BTreeSet::new();
    for r in o.block_map.iter().filter(|r| r.kind == RowKind::Block) {
        let Some(bytes) = fns.get(&r.func).and_then(|s| section_bytes(o, s)) else {
            continue; // OB1's finding
        };
        let (Ok(lo), Ok(hi)) = (
            usize::try_from(r.offset),
            usize::try_from(r.offset.saturating_add(r.size)),
        ) else {
            continue;
        };
        if hi > bytes.len() || lo > hi || !(hi - lo).is_multiple_of(2) {
            continue;
        }
        let words: Vec<u16> = bytes[lo..hi]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let mut k = 0usize;
        while k < words.len() {
            let Decoded::Row { instr, words: n } = decode(table, &words[k..]) else {
                break; // an undecodable word is stage 9's (AN3), not OB4
            };
            let n = usize::from(n.max(1));
            let off = r.offset + 2 * k as u64;
            let last = k + n >= words.len();
            let op = |f: &str| instr.operands.get(&Symbol::new(f)).copied().unwrap_or(0);
            match instr.row.as_str() {
                "bl" | "blx_r" => {
                    call_instrs.insert((&r.func, off));
                    if !o.calls.iter().any(|c| c.func == r.func && c.offset == off) {
                        return false;
                    }
                }
                "bx" => {
                    if op("rm") != 14 || !last || r.end != Some(BlockEnd::Ret) {
                        return false;
                    }
                }
                "pop" if op("pc") != 0 => {
                    if !last || r.end != Some(BlockEnd::Ret) {
                        return false;
                    }
                }
                "mov_r" if op("rd") == 15 => return false,
                _ => {}
            }
            k += n;
        }
    }
    o.calls
        .iter()
        .all(|c| call_instrs.contains(&(&c.func, c.offset)))
}

fn reached(f: &LirFn) -> BTreeSet<u32> {
    let mut seen = BTreeSet::new();
    let mut todo = vec![0u32];
    while let Some(b) = todo.pop() {
        if !seen.insert(b) {
            continue;
        }
        let Some(blk) = f.blocks.iter().find(|x| x.id == b) else {
            continue;
        };
        match &blk.term {
            Terminator::Jump(t) => todo.push(t.block),
            Terminator::Br {
                then, otherwise, ..
            } => {
                todo.push(then.block);
                todo.push(otherwise.block);
            }
            Terminator::Ret(_) | Terminator::Trap(_) => {}
        }
    }
    seen
}

fn has_block_row(o: &Obj, func: &Symbol, block: u32) -> bool {
    o.block_map
        .iter()
        .any(|r| &r.func == func && r.kind == RowKind::Block && r.block == Some(block))
}

fn ob2(o: &Obj, u: &LirUnit) -> bool {
    u.fns
        .iter()
        .all(|f| reached(f).into_iter().all(|k| has_block_row(o, &f.sym, k)))
        && u.bounds.iter().all(|b| has_block_row(o, &b.func, b.block))
        && u.windows.iter().all(|w| {
            o.windows
                .iter()
                .any(|x| x.func == w.func && x.id == w.id && x.kind == w.kind)
        })
}

fn ob7(o: &Obj, u: &LirUnit) -> bool {
    // Rows with a bound: the unit's row, on the block's first row.
    for r in o.block_map.iter().filter(|r| r.bound.is_some()) {
        let Some(k) = r.block else {
            return false;
        };
        if r.kind != RowKind::Block {
            return false;
        }
        let Some(row) = u.bounds.iter().find(|b| b.func == r.func && b.block == k) else {
            return false;
        };
        if r.bound.as_ref() != Some(&row.bound) {
            return false;
        }
        let first = o
            .block_map
            .iter()
            .filter(|x| x.func == r.func && x.kind == RowKind::Block && x.block == Some(k))
            .map(|x| x.offset)
            .min();
        if first != Some(r.offset) {
            return false;
        }
    }
    // Each header has exactly one row with a bound.
    for b in &u.bounds {
        let n = o
            .block_map
            .iter()
            .filter(|r| r.func == b.func && r.block == Some(b.block) && r.bound.is_some())
            .count();
        if n != 1 {
            return false;
        }
    }
    // A call in LIR@1 is a call instruction in the object.
    u.fns.iter().all(|f| {
        let lir = f
            .blocks
            .iter()
            .flat_map(|b| b.instrs.iter())
            .filter(|i| matches!(i.op, Op::Call { .. } | Op::CallSet { .. }))
            .count();
        o.calls.iter().filter(|c| c.func == f.sym).count() == lir
    })
}
