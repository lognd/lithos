//! Stage 9, the binary verifier (test plan v0 rows 24, 25, 26, 34, 35; slice 1 steps A4, A5).
//!
//! Spec: quartzite 29.5.3 AN2 to AN6, 29.5.7 ("Stage-9 refusals have no files of their own: a test
//! builds an `e2e` case in process, changes one thing it names (an image byte, a `blocks` row, a
//! `frame_bytes`, a `bound`), and asserts the one defect `verify_image` returns"), 24.3 item 2;
//! lithos 14.4 IC-OBJ (`verify_image`, `VerifyDefect`, `VerifiedImage`). So this file owns no corpus
//! case: every input is an `e2e/` case of `conformance/quartzite/_toolchain/` built in process
//! (verify, `native_thumb`, `link`), then mutated.
//!
//! Negative cases first: stage 9 must refuse what it cannot verify and never accept a mutated image.
//! After an image byte changes, `Annotation.image` is resealed to the new sha256, so the mutation is
//! the one thing changed.
//!
//! What the assertions rest on (29.5.3 and 29.5.7 as decided by N14-Q238; gaps GAP-1 to GAP-9 of the
//! first draft of this file, [ROWS.md](../../../../docs/spec_review/ST200V7/ROWS.md)):
//! - AN2 is one defect per maximal run of unprovenanced executable bytes, naming the first byte.
//! - An AN3 defect names the offending instruction (for an `end` mismatch the row's last one).
//! - AN4 and AN6 are evaluated only for a function with no AN2 or AN3 defect; a mutation of a checked
//!   fact alone (`frame_bytes`, `bound`) gives exactly one defect, an image or row-boundary mutation
//!   gives its defect, possibly with others.
//! - `trusted_rows` are `rows @<fn>`, `bound @<fn> 0x<addr>`, `calls 0x<addr>` (AN5).
//! - AN4 with disagreeing join depths reports `read` as `u32::MAX`.
//! - An image that is not the annotation's, or not ELF, is the one defect AN7.
//! - A 41.10a symbol has `space_bits` 32 (29.5.1); `functions[].addr` is the byte address.
//! - Kept open: 29.5.7 prints no encoding. Branch targets and the few hand-made words (`b`, `blx r0`,
//!   `sub sp, #4`) follow the Armv7-M ARM Thumb encodings B T1/T2, BLX (register) T1, SUB (SP minus
//!   immediate) T1 (UNVERIFIED against the manual here; the `mc` vectors are the sourced check); row
//!   names come from the table's decode, never from these bits.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use quartzite_corpus::{self as corpus, Case, CaseKind};
use quartzite_emit::{An3, An6, An7, VerifiedImage, VerifyDefect, verify_image};
use quartzite_link::{LinkInput, Region, RegionTable, link};
use quartzite_lir::{ForeignSym, LirTy, LirUnit, Symbol, parse_unit, verify_all};
use quartzite_mc::{Decoded, decode, thumb};
use quartzite_native::{Backend, InstructionRow, native_thumb_with};
use quartzite_obj::{AnnBlock, AnnBound, AnnFn, AnnRowKind, Annotation, BlockEnd, Obj, Provenance};
use regolith_hash::sha256;

// ---------------------------------------------------------------------------------------------
// Building an e2e case in process.

/// The `instructions` record of the Cortex-M4 fixture (`_fixtures/g4/cortex_m4.qzp`).
fn cortex_m4_rows() -> Vec<InstructionRow> {
    // smull and smlal: placeholder cycles, not verified (this test checks code and trace, not timing)
    [
        ("muls", 1, 1),
        ("sdiv", 2, 12),
        ("udiv", 2, 12),
        ("smull", 1, 1),
        ("smlal", 1, 1),
    ]
    .into_iter()
    .map(|(row, cycles_lo, cycles_hi)| InstructionRow {
        row: Symbol::new(row),
        cycles_lo,
        cycles_hi,
    })
    .collect()
}

/// One linked e2e case.
#[derive(Debug, Clone)]
struct Built {
    case: String,
    elf: Vec<u8>,
    ann: Annotation,
}

fn hex(s: &str) -> u64 {
    corpus::hex_u64(s).unwrap_or_else(|e| panic!("corpus: {e}"))
}

fn ty(s: &str) -> LirTy {
    match s {
        "i1" => LirTy::I1,
        "i8" => LirTy::I8,
        "i16" => LirTy::I16,
        "i32" => LirTy::I32,
        "i64" => LirTy::I64,
        "f32" => LirTy::F32,
        "f64" => LirTy::F64,
        _ => panic!("corpus: `{s}` is no LIR@1 type"),
    }
}

fn foreign_syms(dir: &Path) -> Vec<ForeignSym> {
    let b = corpus::read_build(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    b.foreign
        .into_iter()
        .map(|f| ForeignSym {
            sym: Symbol::new(f.sym),
            params: f.params.iter().map(|p| ty(p)).collect(),
            result: f.result.as_deref().map(ty),
            space_bits: 32,
        })
        .collect()
}

fn region_table(dir: &Path) -> RegionTable {
    let r = corpus::read_regions(dir).unwrap_or_else(|e| panic!("corpus: {e}"));
    RegionTable {
        arch: Symbol::new(r.arch),
        regions: r
            .regions
            .into_iter()
            .map(|g| Region {
                name: Symbol::new(g.name),
                space: Symbol::new(g.space),
                lo: hex(&g.lo),
                hi: hex(&g.hi),
                caps: g.caps.into_iter().map(Symbol::new).collect(),
            })
            .collect(),
        place: r
            .place
            .into_iter()
            .map(|(k, v)| (Symbol::new(k), Symbol::new(v)))
            .collect(),
        stack_region: Symbol::new(r.stack_region),
        stack_size: hex(&r.stack_size),
        stack_top: None,
    }
}

fn build(case: &Case) -> Built {
    let dir = &case.path;
    let units: Vec<LirUnit> = corpus::read_units(dir)
        .unwrap_or_else(|e| panic!("corpus: {e}"))
        .into_iter()
        .map(|(n, bytes)| {
            parse_unit(&bytes).unwrap_or_else(|r| panic!("{}: unit {n}: {r:?}", case.name))
        })
        .collect();
    let foreign = foreign_syms(dir);
    let vb = verify_all(&units, &foreign)
        .unwrap_or_else(|r| panic!("{}: verify_all refused: {r:?}", case.name));
    let backend = native_thumb_with(&cortex_m4_rows());
    let objs: Vec<Obj> = units
        .iter()
        .map(|u| {
            backend
                .lower(&vb, u, thumb())
                .unwrap_or_else(|d| panic!("{}: lower {}: {d:?}", case.name, u.name))
        })
        .collect();
    let regions = region_table(dir);
    let linked = link(&LinkInput {
        objs: &objs,
        regions: &regions,
        table: thumb(),
    })
    .unwrap_or_else(|d| panic!("{}: link: {d:?}", case.name));
    Built {
        case: case.name.clone(),
        elf: linked.image.elf,
        ann: linked.annotation,
    }
}

/// Every `e2e` case, built; the skeleton must be among them.
fn built_all() -> Vec<Built> {
    let cases = corpus::cases(CaseKind::E2e);
    assert!(
        cases.iter().any(|c| c.name == "skeleton"),
        "corpus: e2e/skeleton missing"
    );
    cases.iter().map(build).collect()
}

fn verified(b: &Built) -> VerifiedImage {
    verify_image(&b.elf, &b.ann, thumb())
        .unwrap_or_else(|d| panic!("{}: stage 9 refused the unmutated image: {d:?}", b.case))
}

/// The defects of a mutated image; acceptance is a failure (stage 9 never passes what it cannot
/// verify).
fn defects(b: &Built, what: &str, elf: &[u8], ann: &Annotation) -> Vec<VerifyDefect> {
    match verify_image(elf, ann, thumb()) {
        Ok(v) => panic!(
            "{}: {what}: stage 9 accepted the mutated image: {v:?}",
            b.case
        ),
        Err(d) => {
            assert!(!d.is_empty(), "{}: {what}: Err with no defect", b.case);
            d
        }
    }
}

fn first_party(ann: &Annotation) -> Vec<AnnFn> {
    ann.functions
        .iter()
        .filter(|f| f.provenance == Provenance::FirstParty)
        .cloned()
        .collect()
}

/// The `block` rows of a function, ascending.
fn block_rows(ann: &Annotation, f: &Symbol) -> Vec<AnnBlock> {
    let mut v: Vec<AnnBlock> = ann
        .blocks
        .iter()
        .filter(|r| &r.func == f && r.kind == AnnRowKind::Block)
        .cloned()
        .collect();
    v.sort_by_key(|r| r.addr);
    v
}

fn row_index(ann: &Annotation, addr: u64, kind: AnnRowKind) -> usize {
    ann.blocks
        .iter()
        .position(|r| r.addr == addr && r.kind == kind)
        .unwrap_or_else(|| panic!("no {kind:?} row at {addr:#x}"))
}

// ---------------------------------------------------------------------------------------------
// ELF32 little-endian access (ELF itself is the linker's choice; only the address mapping is read).

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn usz(x: u64) -> usize {
    usize::try_from(x).expect("offset fits usize")
}

/// Every file offset that holds the byte at `addr`: `PT_LOAD` program headers and allocated
/// `SHT_PROGBITS` sections.
fn file_offsets(elf: &[u8], addr: u64) -> Vec<usize> {
    assert!(
        elf.len() >= 52 && elf[..4] == [0x7f, b'E', b'L', b'F'] && elf[4] == 1 && elf[5] == 1,
        "image is not ELF32 little-endian"
    );
    let mut out = BTreeSet::new();
    let phoff = usz(u64::from(u32_at(elf, 0x1c)));
    let phentsize = usize::from(u16_at(elf, 0x2a));
    for i in 0..usize::from(u16_at(elf, 0x2c)) {
        let p = phoff + i * phentsize;
        if u32_at(elf, p) != 1 {
            continue;
        }
        let off = u64::from(u32_at(elf, p + 4));
        let va = u64::from(u32_at(elf, p + 8));
        let filesz = u64::from(u32_at(elf, p + 16));
        if addr >= va && addr < va + filesz {
            out.insert(usz(off + addr - va));
        }
    }
    let shoff = usz(u64::from(u32_at(elf, 0x20)));
    let shentsize = usize::from(u16_at(elf, 0x2e));
    for i in 0..usize::from(u16_at(elf, 0x30)) {
        let s = shoff + i * shentsize;
        let flags = u32_at(elf, s + 8);
        if u32_at(elf, s + 4) != 1 || flags & 2 == 0 {
            continue;
        }
        let va = u64::from(u32_at(elf, s + 12));
        let off = u64::from(u32_at(elf, s + 16));
        let size = u64::from(u32_at(elf, s + 20));
        if addr >= va && addr < va + size {
            out.insert(usz(off + addr - va));
        }
    }
    assert!(!out.is_empty(), "no file byte holds {addr:#x}");
    out.into_iter().collect()
}

fn read_u16(elf: &[u8], addr: u64) -> u16 {
    let lo = elf[file_offsets(elf, addr)[0]];
    let hi = elf[file_offsets(elf, addr + 1)[0]];
    u16::from_le_bytes([lo, hi])
}

/// A copy of the image with one halfword changed, and the annotation resealed to it.
fn patched(b: &Built, ann: &Annotation, addr: u64, word: u16) -> (Vec<u8>, Annotation) {
    let mut elf = b.elf.clone();
    let [lo, hi] = word.to_le_bytes();
    for o in file_offsets(&b.elf, addr) {
        elf[o] = lo;
    }
    for o in file_offsets(&b.elf, addr + 1) {
        elf[o] = hi;
    }
    let mut ann = ann.clone();
    ann.image = sha256(&elf);
    (elf, ann)
}

// ---------------------------------------------------------------------------------------------
// Decoding with the table (row names of 29.5.7) and Thumb branch arithmetic.

#[derive(Debug, Clone)]
struct Ins {
    addr: u64,
    row: String,
    words: Vec<u16>,
    rd: Option<i64>,
}

fn instrs(elf: &[u8], row: &AnnBlock) -> Vec<Ins> {
    let n = usz(row.size / 2);
    let words: Vec<u16> = (0..n)
        .map(|i| read_u16(elf, row.addr + 2 * i as u64))
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        match decode(thumb(), &words[i..]) {
            Decoded::Row { instr, words: k } => {
                let k = usize::from(k);
                out.push(Ins {
                    addr: row.addr + 2 * i as u64,
                    row: instr.row.as_str().to_owned(),
                    words: words[i..i + k].to_vec(),
                    rd: instr.operands.get(&Symbol::new("rd")).copied(),
                });
                i += k;
            }
            Decoded::Undefined => panic!("unmutated row at {:#x} does not decode", row.addr),
        }
    }
    out
}

const SP_ROWS: [&str; 4] = ["push", "pop", "add_sp_i7", "sub_sp_i7"];
const FLOW_ROWS: [&str; 7] = ["b", "b_cond", "bl", "bx", "blx_r", "pop", "udf"];

fn changes_sp(i: &Ins) -> bool {
    SP_ROWS.contains(&i.row.as_str()) || (i.row == "mov_r" && i.rd == Some(13))
}

/// One word, no stack-pointer change, no control flow: safe to overwrite.
fn safe(i: &Ins) -> bool {
    i.words.len() == 1
        && !changes_sp(i)
        && !FLOW_ROWS.contains(&i.row.as_str())
        && (i.row != "mov_r" || i.rd != Some(15))
}

fn sext(v: i64, bits: u32) -> i64 {
    let s = 64 - bits;
    (v << s) >> s
}

fn offset(addr: u64, off: i64) -> u64 {
    addr.checked_add_signed(off)
        .expect("branch target in range")
}

/// The target of a direct branch (`b` T2, `b_cond` T1), PC = address + 4.
fn direct_target(i: &Ins) -> Option<u64> {
    let w = i64::from(i.words[0]);
    match i.row.as_str() {
        "b" => Some(offset(i.addr + 4, sext((w & 0x7ff) << 1, 12))),
        "b_cond" => Some(offset(i.addr + 4, sext((w & 0xff) << 1, 9))),
        _ => None,
    }
}

/// `b` T2 from `from` to `to`, when in range.
fn enc_b(from: u64, to: u64) -> Option<u16> {
    let off = i64::try_from(to).ok()? - i64::try_from(from + 4).ok()?;
    if off % 2 != 0 || !(-2048..=2046).contains(&off) {
        return None;
    }
    Some(0xe000 | u16::try_from((off >> 1) & 0x7ff).ok()?)
}

/// `blx r0` (an indirect call).
const BLX_R0: u16 = 0x4780;
/// `nop` (the Thumb pad word, `00 bf`).
const NOP: u16 = 0xbf00;
/// `sub sp, sp, #4`.
const SUB_SP_4: u16 = 0xb081;

/// A word the table decodes to no row, with any second word.
fn undefined_word() -> u16 {
    (0..=u16::MAX)
        .find(|&w| {
            decode(thumb(), &[w, 0x0000]) == Decoded::Undefined
                && decode(thumb(), &[w, 0xffff]) == Decoded::Undefined
        })
        .expect("MC2: some 16-bit word is undefined in the Thumb table")
}

// ---------------------------------------------------------------------------------------------
// A control-flow graph over `block` rows (for picking mutations; stage 9 builds its own).

type Graph = BTreeMap<u64, BTreeSet<u64>>;

fn graph(elf: &[u8], rows: &[AnnBlock]) -> Graph {
    let starts: BTreeSet<u64> = rows.iter().map(|r| r.addr).collect();
    let mut g = Graph::new();
    for (k, r) in rows.iter().enumerate() {
        let ins = instrs(elf, r);
        let mut s = BTreeSet::new();
        for i in &ins {
            if let Some(t) = direct_target(i).filter(|t| starts.contains(t)) {
                s.insert(t);
            }
        }
        let falls = r.end == Some(BlockEnd::Fall) || ins.last().is_some_and(|i| i.row == "b_cond");
        if let Some(next) = rows
            .get(k + 1)
            .filter(|n| falls && n.addr == r.addr + r.size)
        {
            s.insert(next.addr);
        }
        g.insert(r.addr, s);
    }
    g
}

fn reach(g: &Graph, from: &[u64], avoid: Option<u64>) -> BTreeSet<u64> {
    let mut seen = BTreeSet::new();
    let mut todo: Vec<u64> = from.iter().copied().filter(|n| Some(*n) != avoid).collect();
    while let Some(n) = todo.pop() {
        if seen.insert(n) {
            for &m in g.get(&n).into_iter().flatten() {
                if Some(m) != avoid {
                    todo.push(m);
                }
            }
        }
    }
    seen
}

/// The natural loop body of header `h`, header excluded.
fn loop_body(g: &Graph, h: u64) -> BTreeSet<u64> {
    let succ: Vec<u64> = g[&h].iter().copied().collect();
    let fwd = reach(g, &succ, Some(h));
    let mut rev = Graph::new();
    for (&a, bs) in g {
        for &b in bs {
            rev.entry(b).or_default().insert(a);
        }
    }
    let preds: Vec<u64> = rev.get(&h).into_iter().flatten().copied().collect();
    let bwd = reach(&rev, &preds, Some(h));
    fwd.intersection(&bwd).copied().collect()
}

fn has_an3(d: &[VerifyDefect], at: u64, why: An3) -> bool {
    d.contains(&VerifyDefect::AN3 { addr: at, why })
}

fn an2_addrs(d: &[VerifyDefect]) -> Vec<u64> {
    d.iter()
        .filter_map(|x| match x {
            VerifyDefect::AN2 { addr } => Some(*addr),
            _ => None,
        })
        .collect()
}

fn frame_u32(f: &AnnFn) -> u32 {
    u32::try_from(f.frame_bytes).expect("frame fits u32")
}

// ---------------------------------------------------------------------------------------------
// Row 24 (AN2).

#[test]
fn every_executable_byte_is_in_a_block_or_a_foreign_extent() {
    for b in built_all() {
        verified(&b);
        let fp: BTreeSet<Symbol> = first_party(&b.ann).into_iter().map(|f| f.symbol).collect();

        // Each row removed: its bytes are unprovenanced (Q94421 image_object_unprovenanced).
        for (i, row) in b.ann.blocks.iter().enumerate() {
            if !fp.contains(&row.func) {
                continue;
            }
            let mut ann = b.ann.clone();
            ann.blocks.remove(i);
            let d = defects(&b, "a blocks row removed", &b.elf, &ann);
            // One defect for the run, naming its first byte.
            assert_eq!(
                an2_addrs(&d),
                vec![row.addr],
                "{}: AN2 of the removed row {row:?}: {d:?}",
                b.case
            );
        }

        // A row shortened by one halfword: those two bytes lie in no row.
        for (i, row) in b.ann.blocks.iter().enumerate() {
            if !fp.contains(&row.func) || row.size < 4 {
                continue;
            }
            let mut ann = b.ann.clone();
            ann.blocks[i].size -= 2;
            let d = defects(&b, "a blocks row shortened", &b.elf, &ann);
            assert_eq!(
                an2_addrs(&d),
                vec![row.addr + row.size - 2],
                "{}: AN2 at the dropped tail of {row:?}: {d:?}",
                b.case
            );
        }

        // No rows at all: nothing is provenanced.
        let mut ann = b.ann.clone();
        ann.blocks.clear();
        let d = defects(&b, "every blocks row removed", &b.elf, &ann);
        assert!(!an2_addrs(&d).is_empty(), "{}: no AN2: {d:?}", b.case);
    }

    // A foreign function's extent provenances its bytes without rows (AN2 second clause).
    let sk = corpus::find(CaseKind::E2e, "skeleton").expect("e2e/skeleton");
    let b = build(&sk);
    let tick = Symbol::new("tick");
    let mut ann = b.ann.clone();
    let f = ann
        .functions
        .iter_mut()
        .find(|f| f.symbol == tick)
        .expect("skeleton: tick in functions[]");
    f.provenance = Provenance::Foreign {
        block: Symbol::new("ext"),
        sha256: sha256(b""),
    };
    f.context = None;
    ann.blocks.retain(|r| r.func != tick);
    if let Err(d) = verify_image(&b.elf, &ann, thumb()) {
        assert!(
            an2_addrs(&d).is_empty(),
            "skeleton: tick's bytes lie in a foreign extent, no AN2: {d:?}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Row 25 (AN3).

/// A first-party `block` row, its decoded instructions, the other rows of its function.
struct RowCtx {
    rows: Vec<AnnBlock>,
    k: usize,
    ins: Vec<Ins>,
}

fn row_ctxs(b: &Built) -> Vec<RowCtx> {
    let mut out = Vec::new();
    for f in first_party(&b.ann) {
        let rows = block_rows(&b.ann, &f.symbol);
        for k in 0..rows.len() {
            let ins = instrs(&b.elf, &rows[k]);
            out.push(RowCtx {
                rows: rows.clone(),
                k,
                ins,
            });
        }
    }
    out
}

#[test]
#[allow(clippy::too_many_lines)] // one site search per AN3 cause, kept in the one selector of row 25
fn each_an3_refusal_names_its_cause() {
    let all = built_all();
    let undef = undefined_word();
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();

    for b in &all {
        verified(b);
        for c in row_ctxs(b) {
            let row = &c.rows[c.k];
            let last = c.ins.last().expect("a block row holds an instruction");
            let mid: Vec<&Ins> = c.ins[..c.ins.len() - 1]
                .iter()
                .filter(|i| safe(i))
                .collect();

            // An undecodable word.
            if let Some(i) = c.ins.iter().find(|i| safe(i)) {
                let (elf, ann) = patched(b, &b.ann, i.addr, undef);
                let d = defects(b, "undecodable word", &elf, &ann);
                assert!(has_an3(&d, i.addr, An3::Undecodable), "{}: {d:?}", b.case);
                *seen.entry("undecodable").or_default() += 1;
            }

            // A branch that leaves the row before its end, to a successor the row already has
            // (so the target is a start and the graph keeps its loops).
            let succ = if row.end == Some(BlockEnd::Fall) {
                c.rows.get(c.k + 1).map(|n| n.addr)
            } else if last.row == "b" {
                direct_target(last)
            } else {
                None
            };
            if let (Some(i), Some(x)) = (mid.first(), succ)
                && let Some(w) = enc_b(i.addr, x)
            {
                let (elf, ann) = patched(b, &b.ann, i.addr, w);
                let d = defects(b, "mid-row branch", &elf, &ann);
                assert!(
                    has_an3(&d, i.addr, An3::BranchLeavesRow),
                    "{}: {d:?}",
                    b.case
                );
                *seen.entry("leaves_row").or_default() += 1;
            }

            // A direct branch retargeted into the middle of a row: no start.
            if last.row == "b"
                && let Some(x) = direct_target(last)
                && let Some(s) = c.rows.iter().find(|r| r.addr == x)
                && let Some(second) = instrs(&b.elf, s).get(1)
                && let Some(w) = enc_b(last.addr, second.addr)
            {
                let (elf, ann) = patched(b, &b.ann, last.addr, w);
                let d = defects(b, "target not a start", &elf, &ann);
                assert!(
                    has_an3(&d, last.addr, An3::TargetNotAStart),
                    "{}: {d:?}",
                    b.case
                );
                *seen.entry("not_a_start").or_default() += 1;
            }

            // A row whose last instruction does not match its `end`: a `b` or a plain
            // instruction under `end: ret`.
            if row.end == Some(BlockEnd::Branch) && last.row == "b"
                || row.end == Some(BlockEnd::Fall) && safe(last)
            {
                let mut ann = b.ann.clone();
                ann.blocks[row_index(&b.ann, row.addr, AnnRowKind::Block)].end =
                    Some(BlockEnd::Ret);
                let d = defects(b, "end mismatch", &b.elf, &ann);
                assert!(
                    has_an3(&d, last.addr, An3::EndMismatch),
                    "{}: {d:?}",
                    b.case
                );
                *seen.entry("end_mismatch").or_default() += 1;
            }

            // An indirect call with no `calls` row (OB4 admits none).
            if let Some(i) = mid.first() {
                let (elf, ann) = patched(b, &b.ann, i.addr, BLX_R0);
                let d = defects(b, "indirect branch", &elf, &ann);
                assert!(
                    has_an3(&d, i.addr, An3::IndirectBranch),
                    "{}: {d:?}",
                    b.case
                );
                *seen.entry("indirect").or_default() += 1;
            }

            // A branch into a `pad` row: the target row retagged.
            for i in &c.ins {
                let Some(x) = direct_target(i) else { continue };
                // A target row other than the branch's own: retagging its own row would take the
                // branch out of decoding (AN3 decodes no `pool` or `pad` row).
                if x == row.addr || !c.rows.iter().any(|r| r.addr == x) {
                    continue;
                }
                for kind in [AnnRowKind::Pad, AnnRowKind::Pool] {
                    let mut ann = b.ann.clone();
                    let t = &mut ann.blocks[row_index(&b.ann, x, AnnRowKind::Block)];
                    t.kind = kind;
                    t.end = None;
                    t.bound = None;
                    let d = defects(b, "branch into pool or pad", &b.elf, &ann);
                    assert!(
                        has_an3(&d, i.addr, An3::BranchIntoPoolOrPad),
                        "{}: {kind:?}: {d:?}",
                        b.case
                    );
                    *seen.entry("into_pool_or_pad").or_default() += 1;
                }
            }
        }
    }

    for cause in [
        "undecodable",
        "leaves_row",
        "not_a_start",
        "end_mismatch",
        "indirect",
        "into_pool_or_pad",
    ] {
        assert!(
            seen.get(cause).copied().unwrap_or(0) > 0,
            "no e2e case gave a site for AN3 cause `{cause}`; a corpus case is owed"
        );
    }
}

/// Row 78 (AN3 pool cause): a PC-relative load whose pool row is moved to another function is
/// `AN3 pool_load_outside_pool`. `e2e/ops_pool` holds three functions with pools (slice 2 WP-B).
#[test]
fn a_pool_load_outside_its_pool_is_an3() {
    let mut n = 0;
    let mut pool_fns = BTreeSet::new();
    for b in built_all() {
        let fns = first_party(&b.ann);
        for f in &fns {
            let Some(other) = fns.iter().find(|g| g.symbol != f.symbol) else {
                continue;
            };
            let loads: Vec<u64> = block_rows(&b.ann, &f.symbol)
                .iter()
                .flat_map(|r| instrs(&b.elf, r))
                .filter(|i| i.row == "ldr_pc")
                .map(|i| i.addr)
                .collect();
            for (k, p) in b.ann.blocks.iter().enumerate() {
                if p.func != f.symbol || p.kind != AnnRowKind::Pool || loads.is_empty() {
                    continue;
                }
                let mut ann = b.ann.clone();
                ann.blocks[k].func = other.symbol.clone();
                let d = defects(&b, "pool of another function", &b.elf, &ann);
                assert!(
                    d.iter().any(
                        |x| matches!(x, VerifyDefect::AN3 { addr, why: An3::PoolLoadOutsidePool }
                        if loads.contains(addr))
                    ),
                    "{}: {d:?}",
                    b.case
                );
                n += 1;
                if b.case == "ops_pool" {
                    pool_fns.insert(f.symbol.as_str().to_owned());
                }
            }
        }
    }
    assert!(n > 0, "no e2e case holds a pool row and an ldr_pc");
    assert_eq!(
        pool_fns.into_iter().collect::<Vec<_>>(),
        ["main", "mix", "word2"],
        "e2e/ops_pool: each function of its app unit has a pool row and an ldr_pc"
    );
}

// ---------------------------------------------------------------------------------------------
// Row 26 (AN5).

/// The trusted rows of an annotation as AN5 spells them: `rows @<fn>` per first-party function,
/// `bound @<fn> 0x<addr>` per row with a bound, `calls 0x<addr>` per `calls` row with more than one
/// target or at an indirect call (`blx_r`, whose target the image does not name; N14-Q240); each list
/// in ascending address.
fn trusted_names(b: &Built, ann: &Annotation) -> Vec<Symbol> {
    let mut fns = first_party(ann);
    fns.sort_by_key(|f| f.addr);
    let mut out: Vec<Symbol> = fns
        .iter()
        .map(|f| Symbol::new(format!("rows @{}", f.symbol)))
        .collect();
    let mut bounds: Vec<&AnnBlock> = ann.blocks.iter().filter(|r| r.bound.is_some()).collect();
    bounds.sort_by_key(|r| r.addr);
    out.extend(
        bounds
            .iter()
            .map(|r| Symbol::new(format!("bound @{} {:#010x}", r.func, r.addr))),
    );
    let indirect: BTreeSet<u64> = ann
        .blocks
        .iter()
        .filter(|r| r.kind == AnnRowKind::Block)
        .flat_map(|r| instrs(&b.elf, r))
        .filter(|i| i.row == "blx_r")
        .map(|i| i.addr)
        .collect();
    let mut sets: Vec<u64> = ann
        .calls
        .iter()
        .filter(|c| c.targets.len() > 1 || indirect.contains(&c.addr))
        .map(|c| c.addr)
        .collect();
    sets.sort_unstable();
    out.extend(sets.iter().map(|a| Symbol::new(format!("calls {a:#010x}"))));
    out
}

#[test]
fn trusted_rows_are_named_for_the_grade_line_an5() {
    let mut indirect = 0;
    for b in built_all() {
        let v = verified(&b);
        assert_eq!(v, verified(&b), "{}: stage 9 is a pure function", b.case);
        // Row boundaries are always trusted, so the list is never empty.
        assert!(
            !v.trusted_rows.is_empty(),
            "{}: nothing named trusted",
            b.case
        );
        assert_eq!(
            v.trusted_rows,
            trusted_names(&b, &b.ann),
            "{}: trusted rows by name (AN5)",
            b.case
        );
        // An indirect call with a one-target `calls` row: the image names no target, so the row is
        // trusted and named (N14-Q240), never reported as checked.
        for c in &b.ann.calls {
            let Some(row) = b.ann.blocks.iter().find(|r| {
                r.kind == AnnRowKind::Block && r.addr <= c.addr && c.addr < r.addr + r.size
            }) else {
                continue;
            };
            let Some(i) = instrs(&b.elf, row).into_iter().find(|i| i.addr == c.addr) else {
                continue;
            };
            if i.row != "bl" || c.targets.len() != 1 {
                continue;
            }
            // `bl` (two words) becomes `blx r0` plus `nop` (`00 bf`).
            let (mut elf, _) = patched(&b, &b.ann, c.addr, BLX_R0);
            for (k, byte) in NOP.to_le_bytes().into_iter().enumerate() {
                for o in file_offsets(&b.elf, c.addr + 2 + k as u64) {
                    elf[o] = byte;
                }
            }
            let mut ann = b.ann.clone();
            ann.image = sha256(&elf);
            let v2 = verify_image(&elf, &ann, thumb())
                .unwrap_or_else(|d| panic!("{}: blx with a calls row: {d:?}", b.case));
            let want = Symbol::new(format!("calls {:#010x}", c.addr));
            assert!(
                v2.trusted_rows.contains(&want),
                "{}: an indirect call's one target is trusted: {:?}",
                b.case,
                v2.trusted_rows
            );
            indirect += 1;
        }
        // A wrong bound value on a real loop is not detectable (AN5, AN6): it verifies, and stays
        // named as trusted, never as checked.
        for (k, row) in b.ann.blocks.iter().enumerate() {
            let Some(AnnBound::Count(n)) = row.bound else {
                continue;
            };
            let mut ann = b.ann.clone();
            ann.blocks[k].bound = Some(AnnBound::Count(n + 1));
            let v2 = verify_image(&b.elf, &ann, thumb()).unwrap_or_else(|d| {
                panic!("{}: a bound value is trusted, not checked: {d:?}", b.case)
            });
            assert_eq!(v2.trusted_rows, v.trusted_rows, "{}", b.case);
        }
    }
    assert!(
        indirect > 0,
        "no e2e case has a `bl` with a one-target `calls` row (skeleton expected)"
    );
}

/// The stack depth an entry-row prefix reaches: `push` T1 (`0xb400 | M << 8 | list`) and
/// `sub sp, #imm7 * 4` T1 (`0xb080 | imm7`), the prologue forms. The first safe instruction at which
/// the depth equals `frame`, with no other stack-pointer change before it.
fn after_prologue(ins: &[Ins], frame: u64) -> Option<&Ins> {
    let mut depth = 0u64;
    for i in ins {
        if depth == frame && safe(i) {
            return Some(i);
        }
        let w = u64::from(i.words[0]);
        match i.row.as_str() {
            "push" => depth += 4 * (u64::from((w & 0xff).count_ones()) + ((w >> 8) & 1)),
            "sub_sp_i7" => depth += 4 * (w & 0x7f),
            _ if changes_sp(i) || FLOW_ROWS.contains(&i.row.as_str()) => return None,
            _ => {}
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Row 34 (AN4, 24.3 item 2).

#[test]
fn frame_from_every_sp_change_over_the_cfg_equals_frame_bytes() {
    let mut body = 0;
    let mut tick = false;
    // A frame with four parameters, two slots and a nested call (slice 2 WP-B).
    let mut outer = false;
    let mut join = 0;
    for b in built_all() {
        verified(&b);
        for f in first_party(&b.ann) {
            let k = b
                .ann
                .functions
                .iter()
                .position(|g| g.symbol == f.symbol)
                .expect("function row");
            let read = frame_u32(&f);
            // `frame_bytes` off by a word either way: exactly that one defect.
            for stated in [f.frame_bytes + 4, f.frame_bytes.wrapping_sub(4)] {
                if stated > f.frame_bytes + 4 {
                    continue;
                }
                let mut ann = b.ann.clone();
                ann.functions[k].frame_bytes = stated;
                let d = defects(&b, "frame_bytes changed", &b.elf, &ann);
                assert_eq!(
                    d,
                    vec![VerifyDefect::AN4 {
                        func: f.symbol.clone(),
                        read,
                        stated: u32::try_from(stated).expect("fits"),
                    }],
                    "{}",
                    b.case
                );
            }

            let rows = block_rows(&b.ann, &f.symbol);

            // The prologue alone is not the measure: a `sub sp, #4` in the body after the prologue
            // has reached `frame_bytes` makes the deepest point `frame_bytes + 4` (a frameless leaf
            // is the case `frame_bytes` 0, where the prologue is empty).
            if let Some(entry) = rows.iter().find(|r| r.addr == f.addr)
                && let Some(i) = after_prologue(&instrs(&b.elf, entry), f.frame_bytes)
            {
                let (elf, ann) = patched(&b, &b.ann, i.addr, SUB_SP_4);
                let d = defects(&b, "sp change in a body", &elf, &ann);
                assert!(
                    d.contains(&VerifyDefect::AN4 {
                        func: f.symbol.clone(),
                        read: read + 4,
                        stated: read,
                    }),
                    "{}: {d:?}",
                    b.case
                );
                body += 1;
                if b.case == "skeleton" && f.symbol.as_str() == "tick" {
                    tick = true;
                }
                if b.case == "ops_frame" && f.symbol.as_str() == "outer" {
                    outer = true;
                }
            }

            // Depths at a join must agree: a `sub sp, #4` inside a loop body (not the header).
            let g = graph(&b.elf, &rows);
            'h: for h in rows.iter().filter(|r| r.bound.is_some()) {
                for l in loop_body(&g, h.addr) {
                    let lr = rows.iter().find(|r| r.addr == l).expect("row");
                    if let Some(i) = instrs(&b.elf, lr).iter().find(|i| safe(i)) {
                        let (elf, ann) = patched(&b, &b.ann, i.addr, SUB_SP_4);
                        let d = defects(&b, "sp change in a loop body", &elf, &ann);
                        // The depths at the header's join disagree: no depth (AN4).
                        assert!(
                            d.contains(&VerifyDefect::AN4 {
                                func: f.symbol.clone(),
                                read: u32::MAX,
                                stated: read,
                            }),
                            "{}: {d:?}",
                            b.case
                        );
                        join += 1;
                        break 'h;
                    }
                }
            }
        }
    }
    assert!(
        body > 0 && tick,
        "no body site after a prologue in the e2e corpus (skeleton `tick` expected)"
    );
    assert!(
        join > 0,
        "no loop with a body row in the e2e corpus (startup_copy_zero expected)"
    );
    assert!(
        outer,
        "no body site after the prologue of e2e/ops_frame `outer` (slots and a nested call)"
    );
}

// ---------------------------------------------------------------------------------------------
// Row 35 (AN6).

#[test]
fn a_loop_without_a_bound_row_or_an_irreducible_graph_is_a_compiler_defect_an6() {
    let mut irreducible = 0;
    for b in built_all() {
        verified(&b);
        let fp: BTreeSet<Symbol> = first_party(&b.ann).into_iter().map(|f| f.symbol).collect();

        for (k, row) in b.ann.blocks.iter().enumerate() {
            if !fp.contains(&row.func) || row.kind != AnnRowKind::Block {
                continue;
            }
            let mut ann = b.ann.clone();
            let (what, why) = if row.bound.is_some() {
                // A loop header without its bound row.
                ann.blocks[k].bound = None;
                ("bound removed", An6::LoopWithoutBound)
            } else {
                // The unmutated image verified, so a row with no bound heads no loop.
                ann.blocks[k].bound = Some(AnnBound::Count(1));
                ("bound on a non-loop", An6::BoundOnNonLoop)
            };
            let d = defects(&b, what, &b.elf, &ann);
            assert_eq!(
                d,
                vec![VerifyDefect::AN6 {
                    func: row.func.clone(),
                    why
                }],
                "{}: {what} at {:#x}",
                b.case,
                row.addr
            );
        }

        // Irreducible: a branch from outside a loop retargeted to a body row, the header still
        // entered from outside, so the loop has two entries.
        for f in first_party(&b.ann) {
            let rows = block_rows(&b.ann, &f.symbol);
            let g = graph(&b.elf, &rows);
            assert_eq!(
                f.addr % 2,
                0,
                "functions[].addr is the byte address (29.5.3)"
            );
            let entry = f.addr;
            'search: for h in rows.iter().filter(|r| r.bound.is_some()) {
                let body = loop_body(&g, h.addr);
                for &l in &body {
                    for e in &rows {
                        if e.addr == h.addr || body.contains(&e.addr) {
                            continue;
                        }
                        let ins = instrs(&b.elf, e);
                        let last = ins.last().expect("instruction");
                        let Some(old) = direct_target(last).filter(|_| last.row == "b") else {
                            continue;
                        };
                        let Some(w) = enc_b(last.addr, l) else {
                            continue;
                        };
                        let mut g2 = g.clone();
                        let s = g2.get_mut(&e.addr).expect("node");
                        s.remove(&old);
                        s.insert(l);
                        // Two entries: the header from the entry avoiding `l`, and `e` from the
                        // entry avoiding the header (an `e` the header dominates only enlarges the
                        // loop, which stays reducible).
                        if !reach(&g2, &[entry], Some(l)).contains(&h.addr)
                            || !reach(&g2, &[entry], Some(h.addr)).contains(&e.addr)
                        {
                            continue;
                        }
                        let (elf, ann) = patched(&b, &b.ann, last.addr, w);
                        let d = defects(&b, "second loop entry", &elf, &ann);
                        assert!(
                            d.contains(&VerifyDefect::AN6 {
                                func: f.symbol.clone(),
                                why: An6::Irreducible
                            }),
                            "{}: {d:?}",
                            b.case
                        );
                        irreducible += 1;
                        break 'search;
                    }
                }
            }
        }
    }
    assert!(
        irreducible > 0,
        "no e2e case gave a site for a second loop entry; a corpus case is owed"
    );
}

// ---------------------------------------------------------------------------------------------
// Inputs stage 9 cannot verify at all (AN7: the one defect of the run).

fn an7(why: An7) -> Vec<VerifyDefect> {
    vec![VerifyDefect::AN7 { why }]
}

#[test]
fn an_image_stage9_cannot_read_is_refused_never_passed() {
    let all = built_all();
    for b in &all {
        assert_eq!(
            verify_image(&[], &b.ann, thumb()),
            Err(an7(An7::HashMismatch)),
            "{}: empty image",
            b.case
        );
        let half = &b.elf[..b.elf.len() / 2];
        assert_eq!(
            verify_image(half, &b.ann, thumb()),
            Err(an7(An7::HashMismatch)),
            "{}: truncated image",
            b.case
        );
        let mut ann = b.ann.clone();
        ann.image = sha256(b"not this image");
        assert_eq!(
            verify_image(&b.elf, &ann, thumb()),
            Err(an7(An7::HashMismatch)),
            "{}: annotation of another image",
            b.case
        );
        // The hash agrees and the bytes are no ELF image: the second cause.
        for bytes in [&b"not an ELF image"[..], half] {
            let mut ann = b.ann.clone();
            ann.image = sha256(bytes);
            assert_eq!(
                verify_image(bytes, &ann, thumb()),
                Err(an7(An7::NotElf)),
                "{}: bytes that are no ELF image",
                b.case
            );
        }
    }
    for a in &all {
        for b in &all {
            if a.case != b.case {
                assert_eq!(
                    verify_image(&a.elf, &b.ann, thumb()),
                    Err(an7(An7::HashMismatch)),
                    "image of {} with the annotation of {}",
                    a.case,
                    b.case
                );
            }
        }
    }
}

/// N14-L522: `what` is the line after the fixed prefix, `<rule> <what>`; each rule names its subject.
#[test]
fn verify_defect_what_names_rule_and_subject() {
    use quartzite_emit::{An8, An9, An10, An11};
    let f = Symbol::new("main");
    let cases: Vec<(VerifyDefect, String)> = vec![
        (
            VerifyDefect::AN2 { addr: 0x0800_0100 },
            "AN2 unprovenanced executable byte at 0x08000100".into(),
        ),
        (
            VerifyDefect::AN3 {
                addr: 0x20,
                why: An3::Undecodable,
            },
            "AN3 Undecodable at 0x00000020".into(),
        ),
        (
            VerifyDefect::AN4 {
                func: f.clone(),
                read: 8,
                stated: 16,
            },
            format!("AN4 frame of {f} read 8, stated 16"),
        ),
        (
            VerifyDefect::AN6 {
                func: f.clone(),
                why: An6::LoopWithoutBound,
            },
            format!("AN6 LoopWithoutBound in {f}"),
        ),
        (
            VerifyDefect::AN7 {
                why: An7::HashMismatch,
            },
            "AN7 HashMismatch".into(),
        ),
        (
            VerifyDefect::AN8 {
                word: Some(1),
                why: An8::ResetWord,
            },
            "AN8 ResetWord at vector word 1".into(),
        ),
        (
            VerifyDefect::AN8 {
                word: None,
                why: An8::TableShort,
            },
            "AN8 TableShort for the vector table".into(),
        ),
        (
            VerifyDefect::AN9 {
                addr: 0x10,
                why: An9::NoResetFunction,
            },
            "AN9 NoResetFunction at 0x00000010".into(),
        ),
        (
            VerifyDefect::AN10 {
                addr: 0x2000_0000,
                why: An10::Overlap,
            },
            "AN10 Overlap for the segment at 0x20000000".into(),
        ),
        (
            VerifyDefect::AN11 {
                extent: "ram.bss".into(),
                why: An11::Misaligned,
            },
            "AN11 Misaligned for extent ram.bss".into(),
        ),
    ];
    for (d, want) in cases {
        assert_eq!(d.what(), want);
    }
}
