//! Thumb lowering of one `LIR@1` unit to `Obj@1` (29.5.2; rows of 29.5.7).

use std::collections::{BTreeMap, BTreeSet};

use quartzite_lir::{
    ArithOp, BlockLine, DataKind, DivOp, IcmpPred, Init, Instr, IntMode, LirData, LirFn, LirTy,
    LirUnit, Op, Place, SectionKind, ShiftBitOp, Symbol, Terminator, UnaryOp, Value, operands,
    terminator_operands,
};
use quartzite_mc::{McInstr, McTable, encode};
use quartzite_obj::{
    BackendDefect, Binding, BlockEnd, BlockRow, CallRow, FrameRow, LineRow, Obj, ObjReloc,
    ObjSection, ObjSymbol, ObjWindow, Provenance, RowKind, SectionContents, SymKind,
};

/// The architecture profile id of slice 1.
pub(crate) const ARCH: &str = "thumbv7em";

/// Registers pushed by every prologue: `r4`..`r7` (bit list) and `lr`.
const PUSH_REGS: i64 = 0xf0;
/// Bytes pushed by the prologue.
const PUSH_BYTES: u64 = 20;
const SP: i64 = 13;
/// The `SYSm` of `BASEPRI` and of `BASEPRI_MAX` in `mrs` and `msr` (ARMv7-M; the numbers are not
/// verified against the manual text here, the vectors of `mc/thumb` were assembled by LLVM).
const SYSM_BASEPRI: i64 = 17;
const SYSM_BASEPRI_MAX: i64 = 18;
/// `b_cond` condition `ne`.
const COND_NE: i64 = 1;

type Res<T> = Result<T, BackendDefect>;

fn unsupported<T>(what: &'static str) -> Res<T> {
    Err(BackendDefect::Unsupported(what))
}

fn internal<T>(what: impl Into<String>) -> Res<T> {
    Err(BackendDefect::Internal(what.into()))
}

fn ins(row: &str, ops: &[(&str, i64)]) -> McInstr {
    McInstr {
        row: Symbol::new(row),
        operands: ops.iter().map(|(k, v)| (Symbol::new(*k), *v)).collect(),
    }
}

/// One item of a row before layout.
enum Item {
    /// A fixed instruction of one word.
    I(McInstr),
    /// `ldr_pc rt` of a pool entry.
    LdrPool { rt: i64, entry: usize },
    /// `b` to the start of a block.
    B { block: u32 },
    /// `b_cond` to the start of a block.
    Bcond { cond: i64, block: u32 },
    /// `b_cond` to the start of a row of this function (past a guard's trap row).
    BcondRow { cond: i64, row: usize },
    /// `b` to the start of a row of this function (over a pool island).
    BRow { row: usize },
    /// `bl` to a function, with its `calls` row.
    Bl { callee: Symbol },
}

impl Item {
    fn size(&self) -> u64 {
        match self {
            Item::Bl { .. } => 4,
            Item::I(i)
                if matches!(
                    i.row.as_str(),
                    "sdiv" | "udiv" | "smull" | "smlal" | "mrs" | "msr"
                ) =>
            {
                4
            }
            _ => 2,
        }
    }
}

/// The optional instruction rows the core has (16.1b `instructions`); the backend emits a row only
/// when it is here (D9).
#[derive(Debug, Clone, Default)]
pub(crate) struct Instrs(BTreeMap<String, (u32, u32)>);

impl Instrs {
    pub(crate) fn new(rows: impl IntoIterator<Item = (String, u32, u32)>) -> Instrs {
        Instrs(rows.into_iter().map(|(r, lo, hi)| (r, (lo, hi))).collect())
    }

    /// Whether the core has `row`.
    fn has(&self, row: &str) -> bool {
        self.0.contains_key(row)
    }

    /// `Ok` when the core has `row`, else `Q07009 hardware_absent` naming it.
    fn need(&self, row: &'static str) -> Res<()> {
        if self.0.contains_key(row) {
            Ok(())
        } else {
            Err(BackendDefect::HardwareAbsent(row))
        }
    }
}

/// A `block` row before layout.
struct Row {
    block: u32,
    items: Vec<Item>,
    end: Option<BlockEnd>,
}

#[derive(Clone, PartialEq, Eq)]
enum PoolEntry {
    Const(u32),
    Addr { sym: Symbol, addend: i64 },
}

/// A literal pool placed after a row: the entries `start..end` of the function's pool.
struct Island {
    after_row: usize,
    start: usize,
    end: usize,
}

/// The longest run of code one operation or terminator emits; a pool island is placed before an
/// operation when, past it, the oldest `ldr_pc` of the pending entries would be out of reach.
const OP_MAX_BYTES: u64 = 256;
/// Bytes an `ldr_pc` reaches from its word-aligned base (`imm8` words).
const LDR_REACH: u64 = 1020;

/// A position: (row index, item index); an item index equal to the row's length is the row's end.
type Pos = (usize, usize);

fn width(ty: LirTy) -> Res<u32> {
    match ty {
        LirTy::I1 => Ok(1),
        LirTy::I8 => Ok(8),
        LirTy::I16 => Ok(16),
        LirTy::I32 => Ok(32),
        LirTy::I64 => Ok(64),
        LirTy::F32 | LirTy::F64 => unsupported("float value (LI7: no backend lowers floats yet)"),
    }
}

fn mask(w: u32) -> u64 {
    if w >= 64 { u64::MAX } else { (1u64 << w) - 1 }
}

/// The most one `sub sp` or `add sp` moves sp: a 7-bit word count.
const MAX_SP_STEP: u64 = 127 * 4;
/// The highest frame offset of a value: the 8-bit word offset of `ldr`/`str` from sp.
const MAX_VALUE_OFFSET: u64 = 255 * 4;

/// The frame offset and type of every value, the `iconst` values and the end of the value area.
type Values = (BTreeMap<Value, (u64, LirTy)>, BTreeMap<Value, u64>, u64);

/// Where each value lives in the frame. A parameter, a block parameter and a value read outside
/// the block that makes it keep a slot of their own; the others are alive inside one block and
/// share temporary slots: a result takes a slot freed by a value last read before its instruction.
fn assign_values(f: &LirFn) -> Res<Values> {
    let mut vals = BTreeMap::new();
    let mut consts = BTreeMap::new();
    let mut next = 0u64;
    let mut own = |v: Value, ty: LirTy| -> Res<()> {
        width(ty)?;
        vals.insert(v, (next, ty));
        next += if ty == LirTy::I64 { 8 } else { 4 };
        Ok(())
    };
    // The block that makes each value, and the last position that reads it in that block.
    let mut made: BTreeMap<Value, usize> = BTreeMap::new();
    let mut pinned: BTreeSet<Value> = BTreeSet::new();
    let mut last: BTreeMap<Value, usize> = BTreeMap::new();
    for p in &f.params {
        own(p.value, p.ty)?;
    }
    for (k, b) in f.blocks.iter().enumerate() {
        for p in &b.params {
            own(p.value, p.ty)?;
        }
        for i in &b.instrs {
            if let Some(r) = i.result {
                made.insert(r.value, k);
            }
        }
    }
    for (k, b) in f.blocks.iter().enumerate() {
        let reads = b
            .instrs
            .iter()
            .map(|i| operands(&i.op))
            .chain([terminator_operands(&b.term)]);
        for (at, vs) in reads.enumerate() {
            for v in vs {
                match made.get(&v) {
                    Some(&m) if m == k => {
                        last.insert(v, at);
                    }
                    Some(_) => {
                        pinned.insert(v);
                    }
                    None => {}
                }
            }
        }
    }
    for b in &f.blocks {
        for i in &b.instrs {
            let Some(r) = i.result else { continue };
            width(r.ty)?;
            if pinned.contains(&r.value) || r.ty == LirTy::I64 {
                own(r.value, r.ty)?;
            }
            if let Op::Iconst(n) = i.op {
                let m = i128::from(mask(width(r.ty)?));
                let bits = u64::try_from(n.rem_euclid(m + 1))
                    .map_err(|_| BackendDefect::Internal("iconst".into()))?;
                consts.insert(r.value, bits);
            }
        }
    }
    // The temporaries, after the owned slots; each block starts with every one free.
    let base = next;
    let mut count = 0u64;
    for b in &f.blocks {
        let mut busy: Vec<(usize, u64)> = Vec::new();
        let mut free: BTreeSet<u64> = BTreeSet::new();
        for (at, i) in b.instrs.iter().enumerate() {
            busy.retain(|&(end, slot)| {
                let live = end >= at;
                if !live {
                    free.insert(slot);
                }
                live
            });
            let Some(r) = i.result else { continue };
            if pinned.contains(&r.value) || r.ty == LirTy::I64 {
                continue;
            }
            let slot = free.pop_first().unwrap_or_else(|| {
                count += 1;
                count - 1
            });
            vals.insert(r.value, (base + slot * 4, r.ty));
            busy.push((last.get(&r.value).copied().unwrap_or(at), slot));
        }
    }
    next = base + count * 4;
    if next > MAX_VALUE_OFFSET + 4 {
        return unsupported("more than 255 values alive at once (ldr_sp offset)");
    }
    Ok((vals, consts, next))
}

/// The code of one function under construction.
struct FnGen<'a> {
    f: &'a LirFn,
    instrs: &'a Instrs,
    /// Value to (frame offset, type).
    vals: BTreeMap<Value, (u64, LirTy)>,
    /// `iconst` values, masked to their type.
    consts: BTreeMap<Value, u64>,
    /// Frame offsets of the `LIR@1` slots.
    slot_offs: BTreeMap<u32, u64>,
    /// Bytes below the pushed registers.
    area: u64,
    rows: Vec<Row>,
    pool: Vec<PoolEntry>,
    /// Pools placed mid-function; the entries from `pool_start` on go behind the last row.
    islands: Vec<Island>,
    pool_start: usize,
    /// Bytes of code and islands so far, and where the oldest `ldr_pc` of the pending entries is.
    code_off: u64,
    first_ref: Option<u64>,
    /// Start and end of each `LIR@1` line.
    marks: BTreeMap<BlockLine, (Pos, Pos)>,
    /// The `i32` source of each `i64` value made by `sext` (an operand of a `smull`).
    srcs: BTreeMap<Value, Value>,
    /// How many times each value is read.
    uses: BTreeMap<Value, usize>,
}

impl<'a> FnGen<'a> {
    fn new(f: &'a LirFn, instrs: &'a Instrs) -> Res<FnGen<'a>> {
        let (vals, consts, mut next) = assign_values(f)?;
        let mut srcs = BTreeMap::new();
        let mut uses: BTreeMap<Value, usize> = BTreeMap::new();
        for b in &f.blocks {
            for i in &b.instrs {
                for o in operands(&i.op) {
                    *uses.entry(o).or_insert(0) += 1;
                }
                if let (
                    Op::Unary {
                        op: UnaryOp::Sext,
                        a,
                        ..
                    },
                    Some(r),
                ) = (&i.op, i.result)
                    && r.ty == LirTy::I64
                    && vals.get(a).is_some_and(|x| x.1 == LirTy::I32)
                {
                    srcs.insert(r.value, *a);
                }
            }
            for o in terminator_operands(&b.term) {
                *uses.entry(o).or_insert(0) += 1;
            }
        }
        let mut slot_offs = BTreeMap::new();
        for s in &f.slots {
            if s.align > 8 || !s.align.is_power_of_two() {
                return unsupported("slot alignment above 8");
            }
            next = next.div_ceil(s.align) * s.align;
            slot_offs.insert(s.id, next);
            next += s.size;
        }
        // sp is 8-aligned at entry; 20 bytes are pushed, so the area is 4 mod 8.
        let mut area = next.div_ceil(4) * 4;
        if area % 8 != 4 {
            area += 4;
        }
        Ok(FnGen {
            f,
            instrs,
            vals,
            consts,
            slot_offs,
            area,
            rows: Vec::new(),
            pool: Vec::new(),
            islands: Vec::new(),
            pool_start: 0,
            code_off: 0,
            first_ref: None,
            marks: BTreeMap::new(),
            srcs,
            uses,
        })
    }

    fn frame_bytes(&self) -> u64 {
        PUSH_BYTES + self.area
    }

    /// `row` (`sub_sp_i7` or `add_sp_i7`) by the whole area, one instruction per 508 bytes.
    fn adjust_sp(&mut self, row: &str) {
        let mut left = self.area;
        while left > 0 {
            let by = left.min(MAX_SP_STEP);
            self.emit(row, &[("imm7", Self::sp_word(by))]);
            left -= by;
        }
    }

    fn row(&mut self) -> &mut Row {
        self.rows.last_mut().expect("a row is open")
    }

    fn push(&mut self, i: Item) {
        if matches!(i, Item::LdrPool { .. }) {
            self.first_ref.get_or_insert(self.code_off);
        }
        self.code_off += i.size();
        self.row().items.push(i);
    }

    /// Before an operation: put the pending pool entries behind a `b` here when the next operation
    /// could carry the oldest `ldr_pc` past its reach. The island is a `pool` row between two rows of
    /// the block, the first ending in the `b`.
    fn island_if_due(&mut self) {
        let pending = self.pool.len() - self.pool_start;
        let Some(first) = self.first_ref else { return };
        let island_end = (self.code_off + OP_MAX_BYTES + 2).div_ceil(4) * 4 + 4 * pending as u64;
        if island_end - ((first + 4) & !3) <= LDR_REACH {
            return;
        }
        let next = self.rows.len();
        self.push(Item::BRow { row: next });
        let block = self.row().block;
        self.close_row(BlockEnd::Branch);
        self.islands.push(Island {
            after_row: next - 1,
            start: self.pool_start,
            end: self.pool.len(),
        });
        self.pool_start = self.pool.len();
        self.code_off = self.code_off.div_ceil(4) * 4 + 4 * pending as u64;
        self.first_ref = None;
        self.open_row(block);
    }

    fn emit(&mut self, row: &str, ops: &[(&str, i64)]) {
        self.push(Item::I(ins(row, ops)));
    }

    fn pos(&self) -> Pos {
        let r = self.rows.len() - 1;
        (r, self.rows[r].items.len())
    }

    fn open_row(&mut self, block: u32) {
        self.rows.push(Row {
            block,
            items: Vec::new(),
            end: None,
        });
    }

    fn close_row(&mut self, end: BlockEnd) {
        self.row().end = Some(end);
    }

    fn val(&self, v: Value) -> Res<(u64, LirTy)> {
        match self.vals.get(&v) {
            Some(x) => Ok(*x),
            None => internal(format!("@{}: value v{} has no slot", self.f.sym, v.0)),
        }
    }

    fn ty(&self, v: Value) -> Res<LirTy> {
        Ok(self.val(v)?.1)
    }

    fn w(&self, v: Value) -> Res<u32> {
        width(self.ty(v)?)
    }

    fn sp_word(off: u64) -> i64 {
        i64::try_from(off / 4).expect("frame offset is small")
    }

    // frob:accept DUP004 because="ld and st emit the load and the store of one frame slot; the mnemonics differ; drop when frob ~ZQQAAW6 ships"
    fn ld(&mut self, r: i64, v: Value) -> Res<()> {
        let (off, ty) = self.val(v)?;
        if ty == LirTy::I64 {
            return unsupported("an i64 value read by an operation that is not a two-word one");
        }
        self.emit("ldr_sp", &[("rt", r), ("imm8", Self::sp_word(off))]);
        Ok(())
    }

    fn st(&mut self, r: i64, v: Value) -> Res<()> {
        let (off, ty) = self.val(v)?;
        if ty == LirTy::I64 {
            return unsupported("an i64 value written by an operation that is not a two-word one");
        }
        self.emit("str_sp", &[("rt", r), ("imm8", Self::sp_word(off))]);
        Ok(())
    }

    fn pool_entry(&mut self, e: PoolEntry) -> usize {
        if let Some(i) = self.pool[self.pool_start..].iter().position(|x| *x == e) {
            return self.pool_start + i;
        }
        self.pool.push(e);
        self.pool.len() - 1
    }

    fn konst(&mut self, r: i64, k: u32) {
        if k <= 255 {
            self.emit("movs_i8", &[("rd", r), ("imm8", i64::from(k))]);
        } else {
            let entry = self.pool_entry(PoolEntry::Const(k));
            self.push(Item::LdrPool { rt: r, entry });
        }
    }

    // frob:accept DUP004 because="norm and sext differ in the instruction pair emitted for the same width test; drop when frob ~ZQQAAW6 ships"
    /// Keep the low `w` bits of `r`, zero-extended.
    fn norm(&mut self, r: i64, w: u32) {
        if w < 32 {
            let s = i64::from(32 - w);
            self.emit("lsls_i5", &[("rd", r), ("rm", r), ("imm5", s)]);
            self.emit("lsrs_i5", &[("rd", r), ("rm", r), ("imm5", s)]);
        }
    }

    /// Sign-extend the low `w` bits of `r` to 32 bits.
    fn sext(&mut self, r: i64, w: u32) {
        if w < 32 {
            let s = i64::from(32 - w);
            self.emit("lsls_i5", &[("rd", r), ("rm", r), ("imm5", s)]);
            self.emit("asrs_i5", &[("rd", r), ("rm", r), ("imm5", s)]);
        }
    }

    fn mov(&mut self, rd: i64, rm: i64) {
        self.emit("mov_r", &[("rd", rd), ("rm", rm)]);
    }

    fn rr(&mut self, row: &str, rdn: i64, rm: i64) {
        self.emit(row, &[("rdn", rdn), ("rm", rm)]);
    }

    fn rrr(&mut self, row: &str, rd: i64, rn: i64, rm: i64) {
        self.emit(row, &[("rd", rd), ("rn", rn), ("rm", rm)]);
    }

    fn lsr31(&mut self, rd: i64, rm: i64) {
        self.emit("lsrs_i5", &[("rd", rd), ("rm", rm), ("imm5", 31)]);
    }

    /// `r0 = ult(r0, r1)` (Hacker's Delight 2-12). Clobbers `r1`..`r3`.
    fn ult(&mut self) {
        self.emit("mvns", &[("rd", 2), ("rm", 0)]); // r2 = ~a
        self.mov(3, 2);
        self.rr("ands", 3, 1); // r3 = ~a & b
        self.rr("orrs", 2, 1); // r2 = ~a | b
        self.rrr("subs_r", 0, 0, 1); // r0 = a - b
        self.rr("ands", 2, 0);
        self.rr("orrs", 2, 3);
        self.lsr31(0, 2);
    }

    /// `r0 = slt(r0, r1)` on 32-bit values. Clobbers `r1`..`r3`.
    fn slt(&mut self) {
        self.rrr("subs_r", 2, 0, 1); // r2 = d = a - b
        self.mov(3, 0);
        self.rr("eors", 3, 1); // r3 = a ^ b
        self.mov(1, 2);
        self.rr("eors", 1, 0); // r1 = d ^ a
        self.rr("ands", 3, 1);
        self.rr("eors", 3, 2);
        self.lsr31(0, 3);
    }

    /// `r0 = (r0 == r1)`; `ne` gives the negation. Clobbers `r1`, `r2`.
    fn eq(&mut self, ne: bool) {
        self.rr("eors", 0, 1); // x
        self.emit("movs_i8", &[("rd", 2), ("imm8", 0)]);
        self.rrr("subs_r", 2, 2, 0); // -x
        self.rr("orrs", 2, 0); // x | -x
        if !ne {
            self.emit("mvns", &[("rd", 2), ("rm", 2)]);
        }
        self.lsr31(0, 2);
    }

    fn flip_bit0(&mut self) {
        self.emit("movs_i8", &[("rd", 1), ("imm8", 1)]);
        self.rr("eors", 0, 1);
    }

    fn icmp(&mut self, pred: IcmpPred, a: Value, b: Value, out: Value) -> Res<()> {
        let w = self.w(a)?;
        let signed = matches!(pred, IcmpPred::Slt | IcmpPred::Sle);
        // ule and sle are the negation of the swapped strict compare.
        let (lhs, rhs) = match pred {
            IcmpPred::Ule | IcmpPred::Sle => (b, a),
            _ => (a, b),
        };
        self.ld(0, lhs)?;
        self.ld(1, rhs)?;
        if signed {
            self.sext(0, w);
            self.sext(1, w);
        }
        match pred {
            IcmpPred::Eq => self.eq(false),
            IcmpPred::Ne => self.eq(true),
            IcmpPred::Ult => self.ult(),
            IcmpPred::Ule => {
                self.ult();
                self.flip_bit0();
            }
            IcmpPred::Slt => self.slt(),
            IcmpPred::Sle => {
                self.slt();
                self.flip_bit0();
            }
        }
        self.st(0, out)
    }

    /// Open the next two rows of this block: a guard's trap row and the code after it.
    /// The current row ends in a `b_cond` over the trap row (`cond` holds when the case is fine).
    fn guard(&mut self, cond: i64, site: u32) {
        let block = self.rows.last().map_or(0, |r| r.block);
        let row = self.rows.len() + 1;
        self.push(Item::BcondRow { cond, row });
        self.close_row(BlockEnd::Branch);
        self.open_row(block);
        self.konst(0, site);
        self.emit("udf", &[("imm8", 0)]);
        self.close_row(BlockEnd::Trap);
        self.open_row(block);
    }

    /// `udiv urem sdiv srem` with the interpreter's traps (LI2): the core's divide gives 0 for a zero
    /// divisor and wraps the most negative value over -1, so both are tested here (D9). The
    /// remainder is `a - (a / b) * b`; `srem` of the most negative value by -1 is 0 without a test.
    fn div(&mut self, op: DivOp, a: Value, b: Value, site: u32, out: Value) -> Res<()> {
        let signed = matches!(op, DivOp::Sdiv | DivOp::Srem);
        let rem = matches!(op, DivOp::Urem | DivOp::Srem);
        self.instrs.need(if signed { "sdiv" } else { "udiv" })?;
        if rem {
            self.instrs.need("muls")?;
        }
        let w = self.w(a)?;
        self.ld(0, a)?;
        self.ld(1, b)?;
        if signed {
            self.sext(0, w);
            self.sext(1, w);
        }
        // Zero divisor.
        self.emit("cmp_i8", &[("rn", 1), ("imm8", 0)]);
        self.guard(COND_NE, site);
        // Most negative over -1 (a trap for `sdiv` only).
        if op == DivOp::Sdiv {
            self.mov(2, 1);
            self.emit("adds_i8", &[("rdn", 2), ("imm8", 1)]);
            let block = self.rows.last().map_or(0, |r| r.block);
            let past = self.rows.len() + 2;
            self.push(Item::BcondRow {
                cond: COND_NE,
                row: past,
            });
            self.close_row(BlockEnd::Branch);
            self.open_row(block);
            let smin = u32::try_from(-(1i64 << (w - 1)) & 0xffff_ffff).expect("32 bits");
            self.konst(3, smin);
            self.emit("cmp_r", &[("rn", 0), ("rm", 3)]);
            self.guard(COND_NE, site);
        }
        let row = if signed { "sdiv" } else { "udiv" };
        if rem {
            self.rrr(row, 2, 0, 1);
            self.rr("muls", 2, 1);
            self.rrr("subs_r", 0, 0, 2);
        } else {
            self.rrr(row, 0, 0, 1);
        }
        self.norm(0, self.w(out)?);
        self.st(0, out)
    }

    fn shift(&mut self, op: ShiftBitOp, a: Value, b: Value, out: Value) -> Res<()> {
        let Some(&c) = self.consts.get(&b) else {
            return unsupported("shift by a count that is no iconst (no register shift row)");
        };
        let w = self.w(a)?;
        let wide = u64::from(w);
        self.ld(0, a)?;
        match op {
            ShiftBitOp::Shl | ShiftBitOp::Lshr if c >= wide => {
                self.emit("movs_i8", &[("rd", 0), ("imm8", 0)]);
            }
            ShiftBitOp::Shl => {
                if c > 0 {
                    let c = i64::try_from(c).expect("c < 32");
                    self.emit("lsls_i5", &[("rd", 0), ("rm", 0), ("imm5", c)]);
                    self.norm(0, w);
                }
            }
            ShiftBitOp::Lshr => {
                if c > 0 {
                    let c = i64::try_from(c).expect("c < 32");
                    self.emit("lsrs_i5", &[("rd", 0), ("rm", 0), ("imm5", c)]);
                }
            }
            ShiftBitOp::Ashr => {
                self.sext(0, w);
                let c = i64::try_from(c.min(31)).expect("c <= 31");
                if c > 0 {
                    self.emit("asrs_i5", &[("rd", 0), ("rm", 0), ("imm5", c)]);
                }
                self.norm(0, w);
            }
            ShiftBitOp::And | ShiftBitOp::Or | ShiftBitOp::Xor => {
                return internal("shift() of a bit operation");
            }
        }
        self.st(0, out)
    }

    fn space_bits_ok(unit: &LirUnit, space: &Symbol) -> Res<()> {
        match unit.spaces.iter().find(|s| &s.name == space) {
            Some(s) if s.bits == 32 => Ok(()),
            Some(_) => unsupported("address space not 32 bits wide on Thumb"),
            None => internal(format!("space {space} is not declared")),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn op(&mut self, unit: &LirUnit, op: &Op, result: Option<Value>) -> Res<()> {
        let is64 = |v: &Value| self.vals.get(v).is_some_and(|x| x.1 == LirTy::I64);
        if result.as_ref().is_some_and(is64) || operands(op).iter().any(is64) {
            return self.op64(op, result);
        }
        let out = || result.ok_or(BackendDefect::Internal("operation without result".into()));
        match op {
            Op::Iconst(_) => {
                let v = out()?;
                let k = u32::try_from(self.consts[&v])
                    .map_err(|_| BackendDefect::Internal("iconst width".into()))?;
                self.konst(0, k);
                self.st(0, v)
            }
            Op::Fconst(_) | Op::Fcmp { .. } | Op::Float { .. } => {
                unsupported("float operation (LI7: no backend lowers floats yet)")
            }
            Op::Addr { sym, offset } => {
                let v = out()?;
                if self.w(v)? != 32 {
                    return unsupported("addr in a space not 32 bits wide");
                }
                let addend = i64::try_from(*offset)
                    .map_err(|_| BackendDefect::Unsupported("addr offset above i64"))?;
                let entry = self.pool_entry(PoolEntry::Addr {
                    sym: sym.clone(),
                    addend,
                });
                self.push(Item::LdrPool { rt: 0, entry });
                self.st(0, v)
            }
            Op::SlotAddr(k) => {
                let v = out()?;
                let Some(&off) = self.slot_offs.get(k) else {
                    return internal(format!("slot s{k} is not declared"));
                };
                self.mov(0, SP);
                if off > 0 {
                    if off <= 255 {
                        self.emit(
                            "adds_i8",
                            &[("rdn", 0), ("imm8", i64::try_from(off).expect("small"))],
                        );
                    } else {
                        self.konst(1, u32::try_from(off).expect("frame is small"));
                        self.rrr("adds_r", 0, 0, 1);
                    }
                }
                self.st(0, v)
            }
            Op::Arith { op, mode, a, b, .. } => {
                let v = out()?;
                if *mode != IntMode::Wrap {
                    return unsupported("add, sub or mul in a saturating or trapping mode");
                }
                let row = match op {
                    ArithOp::Add => "adds_r",
                    ArithOp::Sub => "subs_r",
                    ArithOp::Mul => {
                        self.instrs.need("muls")?;
                        "muls"
                    }
                };
                let w = self.w(v)?;
                self.ld(0, *a)?;
                self.ld(1, *b)?;
                if row == "muls" {
                    self.rr(row, 0, 1);
                } else {
                    self.rrr(row, 0, 0, 1);
                }
                self.norm(0, w);
                self.st(0, v)
            }
            Op::Div { op, a, b, site } => {
                let v = out()?;
                self.div(*op, *a, *b, *site, v)
            }
            Op::Bits { op, a, b } => {
                let v = out()?;
                let row = match op {
                    ShiftBitOp::And => "ands",
                    ShiftBitOp::Or => "orrs",
                    ShiftBitOp::Xor => "eors",
                    ShiftBitOp::Shl | ShiftBitOp::Lshr | ShiftBitOp::Ashr => {
                        return self.shift(*op, *a, *b, v);
                    }
                };
                self.ld(0, *a)?;
                self.ld(1, *b)?;
                self.rr(row, 0, 1);
                self.st(0, v)
            }
            Op::Icmp { pred, a, b } => {
                let v = out()?;
                self.icmp(*pred, *a, *b, v)
            }
            Op::Unary { op, a, .. } => {
                let v = out()?;
                let wa = self.w(*a)?;
                let wv = self.w(v)?;
                self.ld(0, *a)?;
                match op {
                    UnaryOp::Not => {
                        self.emit("mvns", &[("rd", 0), ("rm", 0)]);
                        self.norm(0, wv);
                    }
                    UnaryOp::Zext => {}
                    UnaryOp::Sext => {
                        self.sext(0, wa);
                        self.norm(0, wv);
                    }
                    UnaryOp::Trunc => self.norm(0, wv),
                    _ => return unsupported("float conversion (LI7: no backend lowers floats)"),
                }
                self.st(0, v)
            }
            Op::Select { cond, a, b } => {
                let v = out()?;
                self.ld(0, *cond)?;
                self.ld(1, *a)?;
                self.ld(2, *b)?;
                self.emit("movs_i8", &[("rd", 3), ("imm8", 0)]);
                self.rrr("subs_r", 3, 3, 0); // mask = -c
                self.rr("eors", 1, 2);
                self.rr("ands", 1, 3);
                self.rr("eors", 1, 2);
                self.st(1, v)
            }
            Op::Load { space, addr, .. } => {
                let v = out()?;
                Self::space_bits_ok(unit, space)?;
                let row = match self.ty(v)? {
                    LirTy::I32 => "ldr_i5",
                    LirTy::I8 => "ldrb_i5",
                    _ => return unsupported("load of a width other than 8 or 32 bits"),
                };
                self.ld(0, *addr)?;
                self.emit(row, &[("rt", 1), ("rn", 0), ("imm5", 0)]);
                self.st(1, v)
            }
            Op::Store {
                space, addr, value, ..
            } => {
                Self::space_bits_ok(unit, space)?;
                let row = match self.ty(*value)? {
                    LirTy::I32 => "str_i5",
                    LirTy::I8 => "strb_i5",
                    _ => return unsupported("store of a width other than 8 or 32 bits"),
                };
                self.ld(0, *addr)?;
                self.ld(1, *value)?;
                self.emit(row, &[("rt", 1), ("rn", 0), ("imm5", 0)]);
                Ok(())
            }
            Op::Call { callee, args } => {
                if args.len() > 4 {
                    return unsupported("call with more than four arguments");
                }
                for (r, a) in (0i64..).zip(args) {
                    self.ld(r, *a)?;
                }
                self.push(Item::Bl {
                    callee: callee.clone(),
                });
                if let Some(v) = result {
                    let w = self.w(v)?;
                    self.norm(0, w);
                    self.st(0, v)?;
                }
                Ok(())
            }
            Op::CallSet { .. } => unsupported("call_set (no checked indirect call shape yet)"),
            Op::MaskRaise(level) => {
                // `masking: threshold` (21.1; N14-L468): read BASEPRI, then write BASEPRI_MAX, which
                // writes only where it masks more. The value read is the result, for the restore.
                let v = out()?;
                self.emit("mrs", &[("rd", 0), ("sysm", SYSM_BASEPRI)]);
                self.konst(1, *level);
                self.emit("msr", &[("sysm", SYSM_BASEPRI_MAX), ("rn", 1)]);
                self.st(0, v)
            }
            Op::MaskRestore(v) => {
                self.ld(0, *v)?;
                self.emit("msr", &[("sysm", SYSM_BASEPRI), ("rn", 0)]);
                Ok(())
            }
            Op::SpSet(_) => unsupported("sp_set (no instruction shape in slice 1)"),
            Op::Barrier => unsupported("barrier (no instruction shape in slice 1)"),
            Op::Wait => {
                self.emit("wfi", &[]);
                Ok(())
            }
        }
    }

    /// Word `k` (0 low, 1 high) of the frame value `v`, into `r`.
    // frob:accept DUP004 because="ldw and stw emit the load and the store of one word at a frame offset; the mnemonics differ; drop when frob ~ZQQAAW6 ships"
    fn ldw(&mut self, r: i64, v: Value, k: u64) -> Res<()> {
        let (off, _) = self.val(v)?;
        self.emit("ldr_sp", &[("rt", r), ("imm8", Self::sp_word(off + 4 * k))]);
        Ok(())
    }

    fn stw(&mut self, r: i64, v: Value, k: u64) -> Res<()> {
        let (off, _) = self.val(v)?;
        self.emit("str_sp", &[("rt", r), ("imm8", Self::sp_word(off + 4 * k))]);
        Ok(())
    }

    /// The two-word forms (N14-Q297): `sext`, `zext` and `trunc` to and from `i64`, `add` and `sub`
    /// (flag pair), `mul` of two sign-extended words (`smull`), `and`, `or`, `xor` and `ashr` by an
    /// `iconst`. Anything else on an `i64` is refused by name.
    #[allow(clippy::too_many_lines)]
    fn op64(&mut self, op: &Op, result: Option<Value>) -> Res<()> {
        let Some(v) = result else {
            return unsupported(
                "an i64 value stored, passed or compared (a two-word value is narrowed first)",
            );
        };
        match op {
            Op::Iconst(_) => {
                let bits = self.consts[&v];
                let lo = u32::try_from(bits & 0xFFFF_FFFF).expect("masked");
                let hi = u32::try_from(bits >> 32).expect("32 bits");
                self.konst(0, lo);
                self.konst(1, hi);
                self.stw(0, v, 0)?;
                self.stw(1, v, 1)
            }
            Op::Unary {
                op: UnaryOp::Sext | UnaryOp::Zext,
                a,
                ..
            } if self.ty(v)? == LirTy::I64 => {
                let wa = self.w(*a)?;
                self.ldw(0, *a, 0)?;
                if matches!(
                    op,
                    Op::Unary {
                        op: UnaryOp::Sext,
                        ..
                    }
                ) {
                    self.sext(0, wa);
                    self.emit("asrs_i5", &[("rd", 1), ("rm", 0), ("imm5", 31)]);
                } else {
                    self.emit("movs_i8", &[("rd", 1), ("imm8", 0)]);
                }
                self.stw(0, v, 0)?;
                self.stw(1, v, 1)
            }
            Op::Unary {
                op: UnaryOp::Trunc,
                a,
                ..
            } if self.ty(*a)? == LirTy::I64 => {
                let wv = self.w(v)?;
                self.ldw(0, *a, 0)?;
                self.norm(0, wv);
                self.st(0, v)
            }
            Op::Arith {
                op: ArithOp::Mul,
                mode: IntMode::Wrap,
                a,
                b,
                ..
            } => {
                let (Some(&sa), Some(&sb)) = (self.srcs.get(a), self.srcs.get(b)) else {
                    return unsupported(
                        "i64 mul of an operand that is not a sign-extended 32-bit value",
                    );
                };
                self.instrs.need("smull")?;
                self.ldw(2, sa, 0)?;
                self.ldw(3, sb, 0)?;
                self.emit("smull", &[("rdlo", 0), ("rdhi", 1), ("rn", 2), ("rm", 3)]);
                self.stw(0, v, 0)?;
                self.stw(1, v, 1)
            }
            Op::Arith {
                op: aop @ (ArithOp::Add | ArithOp::Sub),
                mode: IntMode::Wrap,
                a,
                b,
                ..
            } => {
                self.ldw(0, *a, 0)?;
                self.ldw(1, *a, 1)?;
                self.ldw(2, *b, 0)?;
                self.ldw(3, *b, 1)?;
                if *aop == ArithOp::Add {
                    self.rrr("adds_r", 0, 0, 2);
                    self.rr("adcs", 1, 3);
                } else {
                    self.rrr("subs_r", 0, 0, 2);
                    self.rr("sbcs", 1, 3);
                }
                self.stw(0, v, 0)?;
                self.stw(1, v, 1)
            }
            Op::Bits {
                op: bop @ (ShiftBitOp::And | ShiftBitOp::Or | ShiftBitOp::Xor),
                a,
                b,
            } => {
                let row = match bop {
                    ShiftBitOp::And => "ands",
                    ShiftBitOp::Or => "orrs",
                    _ => "eors",
                };
                for k in 0..2 {
                    self.ldw(0, *a, k)?;
                    self.ldw(1, *b, k)?;
                    self.rr(row, 0, 1);
                    self.stw(0, v, k)?;
                }
                Ok(())
            }
            Op::Bits {
                op: ShiftBitOp::Ashr,
                a,
                b,
            } => {
                let Some(&c) = self.consts.get(b) else {
                    return unsupported("i64 shift by a count that is no iconst");
                };
                self.ldw(0, *a, 0)?;
                self.ldw(1, *a, 1)?;
                let imm = |n: u64| i64::try_from(n).expect("count < 32");
                match c {
                    0 => {}
                    1..=31 => {
                        self.emit("lsrs_i5", &[("rd", 0), ("rm", 0), ("imm5", imm(c))]);
                        self.emit("lsls_i5", &[("rd", 2), ("rm", 1), ("imm5", imm(32 - c))]);
                        self.rr("orrs", 0, 2);
                        self.emit("asrs_i5", &[("rd", 1), ("rm", 1), ("imm5", imm(c))]);
                    }
                    32 => {
                        self.mov(0, 1);
                        self.emit("asrs_i5", &[("rd", 1), ("rm", 1), ("imm5", 31)]);
                    }
                    33..=63 => {
                        self.emit("asrs_i5", &[("rd", 0), ("rm", 1), ("imm5", imm(c - 32))]);
                        self.emit("asrs_i5", &[("rd", 1), ("rm", 1), ("imm5", 31)]);
                    }
                    _ => return unsupported("i64 shift by 64 or more"),
                }
                self.stw(0, v, 0)?;
                self.stw(1, v, 1)
            }
            _ => unsupported(
                "an i64 operation outside the two-word forms (add, sub, mul of sext words, and, or, xor, ashr, sext, zext, trunc)",
            ),
        }
    }

    /// A `mul` of two sign-extended words directly followed by the `add` that reads it alone: one
    /// `smlal` (accumulate into the other addend) when the core has the row.
    #[allow(clippy::many_single_char_names)]
    fn fuse_smlal(&self, ins: &[Instr], i: usize) -> Option<(Value, Value, Value, Value)> {
        if !self.instrs.has("smlal") {
            return None;
        }
        let (
            Op::Arith {
                op: ArithOp::Mul,
                mode: IntMode::Wrap,
                a,
                b,
                ..
            },
            Some(m),
        ) = (&ins.get(i)?.op, ins.get(i)?.result)
        else {
            return None;
        };
        let (
            Op::Arith {
                op: ArithOp::Add,
                mode: IntMode::Wrap,
                a: x,
                b: y,
                ..
            },
            Some(s),
        ) = (&ins.get(i + 1)?.op, ins.get(i + 1)?.result)
        else {
            return None;
        };
        let acc = match (*x == m.value, *y == m.value) {
            (true, false) => *y,
            (false, true) => *x,
            _ => return None,
        };
        (m.ty == LirTy::I64 && self.uses.get(&m.value) == Some(&1)).then_some(())?;
        let (sa, sb) = (*self.srcs.get(a)?, *self.srcs.get(b)?);
        let _ = s;
        Some((acc, sa, sb, s.value))
    }

    fn epilogue(&mut self) {
        self.adjust_sp("add_sp_i7");
        self.emit("pop", &[("regs", PUSH_REGS), ("pc", 1)]);
    }

    fn term(&mut self, t: &Terminator, block: u32) -> Res<()> {
        match t {
            Terminator::Jump(tg) => {
                let Some(target) = self.f.blocks.iter().find(|b| b.id == tg.block) else {
                    return internal(format!("@{}: no block b{}", self.f.sym, tg.block));
                };
                if tg.args.len() != target.params.len() {
                    return internal("jump arity");
                }
                if tg.args.len() > 8 {
                    return unsupported("jump with more than eight block arguments");
                }
                let params: Vec<Value> = target.params.iter().map(|p| p.value).collect();
                for (r, a) in (0i64..).zip(&tg.args) {
                    self.ld(r, *a)?;
                }
                for (r, p) in (0i64..).zip(&params) {
                    self.st(r, *p)?;
                }
                self.push(Item::B { block: tg.block });
                self.close_row(BlockEnd::Branch);
            }
            Terminator::Br {
                cond,
                then,
                otherwise,
            } => {
                if !then.args.is_empty() || !otherwise.args.is_empty() {
                    return unsupported("br with block arguments (no edge block shape yet)");
                }
                self.ld(0, *cond)?;
                self.emit("cmp_i8", &[("rn", 0), ("imm8", 0)]);
                self.push(Item::Bcond {
                    cond: COND_NE,
                    block: then.block,
                });
                self.close_row(BlockEnd::Branch);
                self.open_row(block);
                self.push(Item::B {
                    block: otherwise.block,
                });
                self.close_row(BlockEnd::Branch);
            }
            Terminator::Ret(v) => {
                if let Some(v) = v {
                    self.ld(0, *v)?;
                }
                self.epilogue();
                self.close_row(BlockEnd::Ret);
            }
            Terminator::Trap(site) => {
                self.konst(0, *site);
                self.emit("udf", &[("imm8", 0)]);
                self.close_row(BlockEnd::Trap);
            }
        }
        Ok(())
    }

    fn generate(&mut self, unit: &LirUnit) -> Res<()> {
        if self.f.params.len() > 4 {
            return unsupported("function with more than four parameters");
        }
        if self.f.params.iter().any(|p| p.ty == LirTy::I64) {
            return unsupported("an i64 parameter");
        }
        for (k, b) in self.f.blocks.iter().enumerate() {
            if usize::try_from(b.id).ok() != Some(k) {
                return internal(format!("@{}: blocks not numbered in order", self.f.sym));
            }
        }
        let f = self.f;
        for b in &f.blocks {
            self.open_row(b.id);
            if b.id == 0 {
                self.emit("push", &[("regs", PUSH_REGS), ("lr", 1)]);
                self.adjust_sp("sub_sp_i7");
                for (r, p) in (0i64..).zip(&f.params) {
                    self.st(r, p.value)?;
                }
            }
            let mut i = 0;
            while i < b.instrs.len() {
                self.island_if_due();
                let start = self.pos();
                let line = u32::try_from(i).map_err(|_| BackendDefect::Internal("line".into()))?;
                if let Some((acc, sa, sb, out)) = self.fuse_smlal(&b.instrs, i) {
                    // the `mul` line has no code of its own; the `add` line is the `smlal`
                    self.ldw(0, acc, 0)?;
                    self.ldw(1, acc, 1)?;
                    self.ldw(2, sa, 0)?;
                    self.ldw(3, sb, 0)?;
                    self.emit("smlal", &[("rdlo", 0), ("rdhi", 1), ("rn", 2), ("rm", 3)]);
                    self.stw(0, out, 0)?;
                    self.stw(1, out, 1)?;
                    let end = self.pos();
                    self.marks
                        .insert(BlockLine { block: b.id, line }, (start, start));
                    self.marks.insert(
                        BlockLine {
                            block: b.id,
                            line: line + 1,
                        },
                        (start, end),
                    );
                    i += 2;
                    continue;
                }
                let instr = &b.instrs[i];
                self.op(unit, &instr.op, instr.result.map(|p| p.value))?;
                let end = self.pos();
                self.marks
                    .insert(BlockLine { block: b.id, line }, (start, end));
                i += 1;
            }
            self.island_if_due();
            let start = self.pos();
            self.term(&b.term, b.id)?;
            let end = self.pos();
            let line = u32::try_from(b.instrs.len())
                .map_err(|_| BackendDefect::Internal("line".into()))?;
            self.marks
                .insert(BlockLine { block: b.id, line }, (start, end));
        }
        Ok(())
    }
}

/// A laid-out function: its section bytes and the rows of the record.
struct FnOut {
    bytes: Vec<u8>,
    block_map: Vec<BlockRow>,
    relocs: Vec<(u64, Symbol, Symbol, i64)>,
    calls: Vec<CallRow>,
    windows: Vec<ObjWindow>,
    lines: Vec<LineRow>,
}

/// The `pad` row from `from` to the pool at `at`, then the `pool` row of `size` bytes; a row of no
/// bytes is not written.
fn pool_rows(func: &Symbol, from: u64, at: u64, size: u64, rows: &mut Vec<BlockRow>) {
    for (kind, offset, size) in [(RowKind::Pad, from, at - from), (RowKind::Pool, at, size)] {
        if size > 0 {
            rows.push(BlockRow {
                func: func.clone(),
                kind,
                block: None,
                offset,
                size,
                end: None,
                bound: None,
            });
        }
    }
}

fn pad_bytes(table: &McTable, n: u64, bytes: &mut Vec<u8>) -> Res<()> {
    let pad = table.pad();
    if pad.is_empty() && n > 0 {
        return internal("the table states no pad bytes");
    }
    for j in 0..n {
        bytes.push(pad[usize::try_from(j).unwrap_or(0) % pad.len()]);
    }
    Ok(())
}

/// The pad up to the word of the pool of `entries`, then the entries (one `abs32` relocation each
/// for an address word).
fn pool_bytes(
    g: &FnGen<'_>,
    table: &McTable,
    entries: std::ops::Range<usize>,
    entry_off: &[u64],
    bytes: &mut Vec<u8>,
    relocs: &mut Vec<(u64, Symbol, Symbol, i64)>,
) -> Res<()> {
    if let Some(first) = entries.clone().next() {
        let pad = entry_off[first] - bytes.len() as u64;
        pad_bytes(table, pad, bytes)?;
    }
    for k in entries {
        match &g.pool[k] {
            PoolEntry::Const(c) => bytes.extend_from_slice(&c.to_le_bytes()),
            PoolEntry::Addr { sym, addend } => {
                relocs.push((entry_off[k], Symbol::new("abs32"), sym.clone(), *addend));
                bytes.extend_from_slice(&[0; 4]);
            }
        }
    }
    Ok(())
}

fn field(name: &str, v: i64, lo: i64, hi: i64, what: &'static str) -> Res<(String, i64)> {
    if v < lo || v > hi {
        return unsupported(what);
    }
    Ok((name.to_owned(), v))
}

// frob:accept DUP002 because="the layout match resolves one item kind per arm with its own range message; the arms match in shape only; drop when frob ~ZQQAAW6 ships"
#[allow(clippy::too_many_lines)]
fn layout(g: &FnGen<'_>, unit: &LirUnit, table: &McTable) -> Res<FnOut> {
    let func = g.f.sym.clone();
    // Offsets of every row and item. Behind a row with an island come the pad and the pool; the
    // last pool goes behind the last row.
    let mut row_off = Vec::with_capacity(g.rows.len());
    let mut item_off: Vec<Vec<u64>> = Vec::with_capacity(g.rows.len());
    // The offset of each island's pool (the last one is the tail pool) and the pad before it.
    let mut pool_at: Vec<(u64, u64)> = Vec::new();
    let mut at = 0u64;
    let mut islands = g.islands.iter().peekable();
    for (k, r) in g.rows.iter().enumerate() {
        row_off.push(at);
        let mut v = Vec::with_capacity(r.items.len() + 1);
        for i in &r.items {
            v.push(at);
            at += i.size();
        }
        v.push(at);
        item_off.push(v);
        if let Some(isl) = islands.next_if(|i| i.after_row == k) {
            let pool_off = at.div_ceil(4) * 4;
            pool_at.push((at, pool_off));
            at = pool_off + 4 * (isl.end - isl.start) as u64;
        }
    }
    let code_end = at;
    let tail_start = g.pool_start;
    let pos_off = |p: Pos| item_off[p.0][p.1];
    let mut block_start: BTreeMap<u32, u64> = BTreeMap::new();
    for (k, r) in g.rows.iter().enumerate() {
        block_start.entry(r.block).or_insert(row_off[k]);
    }
    let padded = code_end.div_ceil(4) * 4;
    let pool_off = padded;
    let total = pool_off + 4 * (g.pool.len() - tail_start) as u64;
    // The offset of each pool entry.
    let mut entry_off: Vec<u64> = Vec::with_capacity(g.pool.len());
    for (isl, (_, off)) in g.islands.iter().zip(&pool_at) {
        entry_off.extend((0..(isl.end - isl.start) as u64).map(|j| off + 4 * j));
    }
    entry_off.extend((0..(g.pool.len() - tail_start) as u64).map(|j| pool_off + 4 * j));

    let mut bytes: Vec<u8> = Vec::with_capacity(usize::try_from(total).unwrap_or(0));
    let mut relocs = Vec::new();
    let mut calls = Vec::new();
    for (k, r) in g.rows.iter().enumerate() {
        for (j, it) in r.items.iter().enumerate() {
            let p = item_off[k][j];
            let pi = i64::try_from(p).map_err(|_| BackendDefect::Internal("offset".into()))?;
            let mi = match it {
                Item::I(i) => i.clone(),
                Item::LdrPool { rt, entry } => {
                    let base = (p + 4) & !3;
                    let target = entry_off[*entry];
                    let imm = i64::try_from((target - base) / 4).unwrap_or(i64::MAX);
                    let (n, v) = field("imm8", imm, 0, 255, "literal pool out of ldr_pc range")?;
                    ins("ldr_pc", &[("rt", *rt), (n.as_str(), v)])
                }
                Item::B { block } => {
                    let tgt = i64::try_from(block_start[block])
                        .map_err(|_| BackendDefect::Internal("offset".into()))?;
                    let (n, v) = field(
                        "imm11",
                        (tgt - (pi + 4)) / 2,
                        -1024,
                        1023,
                        "branch out of b range",
                    )?;
                    ins("b", &[(n.as_str(), v)])
                }
                Item::BRow { row } => {
                    let tgt = i64::try_from(row_off[*row])
                        .map_err(|_| BackendDefect::Internal("offset".into()))?;
                    let (n, v) = field(
                        "imm11",
                        (tgt - (pi + 4)) / 2,
                        -1024,
                        1023,
                        "branch out of b range",
                    )?;
                    ins("b", &[(n.as_str(), v)])
                }
                Item::Bcond { cond, block } => {
                    let tgt = i64::try_from(block_start[block])
                        .map_err(|_| BackendDefect::Internal("offset".into()))?;
                    let (n, v) = field(
                        "imm8",
                        (tgt - (pi + 4)) / 2,
                        -128,
                        127,
                        "conditional branch out of b_cond range",
                    )?;
                    ins("b_cond", &[("cond", *cond), (n.as_str(), v)])
                }
                Item::BcondRow { cond, row } => {
                    let tgt = i64::try_from(row_off[*row])
                        .map_err(|_| BackendDefect::Internal("offset".into()))?;
                    let (n, v) = field(
                        "imm8",
                        (tgt - (pi + 4)) / 2,
                        -128,
                        127,
                        "conditional branch out of b_cond range",
                    )?;
                    ins("b_cond", &[("cond", *cond), (n.as_str(), v)])
                }
                Item::Bl { callee } => {
                    relocs.push((p, Symbol::new("bl"), callee.clone(), 0));
                    calls.push(CallRow {
                        func: func.clone(),
                        offset: p,
                        targets: vec![callee.clone()],
                    });
                    ins("bl", &[("imm24", 0)])
                }
            };
            let words = encode(table, &mi).map_err(|e| {
                BackendDefect::Internal(format!("@{func}: encode {}: {e:?}", mi.row))
            })?;
            if words.len() as u64 * 2 != it.size() {
                return internal(format!("@{func}: {} is not {} bytes", mi.row, it.size()));
            }
            for w in words {
                bytes.extend_from_slice(&w.to_le_bytes());
            }
        }
        if let Some(isl) = g.islands.iter().find(|i| i.after_row == k) {
            pool_bytes(
                g,
                table,
                isl.start..isl.end,
                &entry_off,
                &mut bytes,
                &mut relocs,
            )?;
        }
    }
    if padded > code_end {
        pad_bytes(table, padded - code_end, &mut bytes)?;
    }
    pool_bytes(
        g,
        table,
        tail_start..g.pool.len(),
        &entry_off,
        &mut bytes,
        &mut relocs,
    )?;

    // block_map.
    let bounds: BTreeMap<u32, _> = unit
        .bounds
        .iter()
        .filter(|b| b.func == func)
        .map(|b| (b.block, b.bound.clone()))
        .collect();
    let mut block_map = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (k, r) in g.rows.iter().enumerate() {
        let size = item_off[k][r.items.len()] - row_off[k];
        if size == 0 {
            return internal(format!("@{func}: empty row of b{}", r.block));
        }
        let first = seen.insert(r.block);
        block_map.push(BlockRow {
            func: func.clone(),
            kind: RowKind::Block,
            block: Some(r.block),
            offset: row_off[k],
            size,
            end: r.end,
            bound: if first {
                bounds.get(&r.block).cloned()
            } else {
                None
            },
        });
        if let Some(i) = g.islands.iter().position(|i| i.after_row == k) {
            let isl = &g.islands[i];
            let (from, at) = pool_at[i];
            pool_rows(
                &func,
                from,
                at,
                4 * (isl.end - isl.start) as u64,
                &mut block_map,
            );
        }
    }
    pool_rows(&func, code_end, pool_off, total - pool_off, &mut block_map);

    let mark = |bl: BlockLine| {
        g.marks.get(&bl).copied().ok_or_else(|| {
            BackendDefect::Internal(format!("@{func}: no line b{}.{}", bl.block, bl.line))
        })
    };
    let mut windows = Vec::new();
    for w in unit.windows.iter().filter(|w| w.func == func) {
        windows.push(ObjWindow {
            id: w.id,
            kind: w.kind,
            func: func.clone(),
            offset_lo: pos_off(mark(w.from)?.0),
            offset_hi: pos_off(mark(w.to)?.1),
        });
    }
    let mut lines = Vec::new();
    for s in unit.spans.iter().filter(|s| s.func == func) {
        lines.push(LineRow {
            func: func.clone(),
            offset: pos_off(mark(s.at)?.0),
            span: s.pos.clone(),
        });
    }
    lines.sort_by_key(|l| l.offset);
    windows.sort_by_key(|w| w.id);
    Ok(FnOut {
        bytes,
        block_map,
        relocs,
        calls,
        windows,
        lines,
    })
}

fn place_sym(p: Option<&Place>) -> Symbol {
    match p {
        None | Some(Place::Default) => Symbol::new("default"),
        Some(Place::Named(n)) => n.clone(),
    }
}

fn kind_rank(k: SectionKind) -> u8 {
    match k {
        SectionKind::Vectors => 0,
        SectionKind::Code => 1,
        SectionKind::Rodata => 2,
        SectionKind::Data => 3,
        SectionKind::Bss => 4,
        SectionKind::Noinit => 5,
    }
}

fn data_section_kind(d: &LirData) -> SectionKind {
    if d.vectors {
        return SectionKind::Vectors;
    }
    match d.kind {
        DataKind::Rodata => SectionKind::Rodata,
        DataKind::Data => SectionKind::Data,
        DataKind::Bss => SectionKind::Bss,
        DataKind::Noinit => SectionKind::Noinit,
    }
}

/// Data relocations of one item: offset, symbol, addend.
type DataRelocs = Vec<(u64, Symbol, i64)>;

/// A data item's section, its relocations (offset, symbol, addend) and its size.
fn lower_data(unit: &LirUnit, d: &LirData) -> Res<(ObjSection, DataRelocs, u64)> {
    let kind = data_section_kind(d);
    let name = if d.vectors {
        Symbol::new("vectors")
    } else {
        Symbol::new(format!("{}.{}", crate::thumb::kind_word(d.kind), d.sym))
    };
    let mut bytes = Vec::new();
    let mut relocs = Vec::new();
    for i in &d.init {
        match i {
            Init::Bytes(b) => bytes.extend_from_slice(b),
            Init::Zero(n) => {
                bytes.resize(bytes.len() + usize::try_from(*n).unwrap_or(0), 0);
            }
            Init::Addr { sym, offset } => {
                FnGen::space_bits_ok(unit, &d.space)?;
                let addend = i64::try_from(*offset)
                    .map_err(|_| BackendDefect::Unsupported("addr offset above i64"))?;
                relocs.push((bytes.len() as u64, sym.clone(), addend));
                bytes.extend_from_slice(&[0; 4]);
            }
        }
    }
    let size = bytes.len() as u64;
    let contents = match d.kind {
        DataKind::Bss | DataKind::Noinit => SectionContents::Size(size),
        DataKind::Rodata | DataKind::Data => SectionContents::Bytes(bytes),
    };
    Ok((
        ObjSection {
            name,
            kind,
            place: place_sym(Some(&d.place)),
            align: d.align,
            contents,
        },
        relocs,
        size,
    ))
}

pub(crate) fn kind_word(k: DataKind) -> &'static str {
    match k {
        DataKind::Rodata => "rodata",
        DataKind::Data => "data",
        DataKind::Bss => "bss",
        DataKind::Noinit => "noinit",
    }
}

/// Lower one unit (OB1 to OB7). A pure function of the unit and the table (OB6).
#[allow(clippy::too_many_lines)] // one pass over data, one over functions, then ordering
pub(crate) fn lower_unit(unit: &LirUnit, table: &McTable, instrs: &Instrs) -> Res<Obj> {
    struct Sec {
        section: ObjSection,
        symbol: ObjSymbol,
        relocs: Vec<(u64, Symbol, Symbol, i64)>,
    }
    let abs = Symbol::new("abs32");
    // Functions the vector table names are roots.
    let roots: Vec<&Symbol> = unit
        .data
        .iter()
        .filter(|d| d.vectors)
        .flat_map(|d| d.init.iter())
        .filter_map(|i| match i {
            Init::Addr { sym, .. } => Some(sym),
            _ => None,
        })
        .collect();

    let mut secs: Vec<Sec> = Vec::new();
    for d in &unit.data {
        let (section, relocs, size) = lower_data(unit, d)?;
        let symbol = ObjSymbol {
            name: d.sym.clone(),
            section: section.name.clone(),
            offset: 0,
            size,
            kind: SymKind::Object,
            binding: Binding::Global,
            root: d.vectors,
        };
        let relocs = relocs
            .into_iter()
            .map(|(o, s, a)| (o, abs.clone(), s, a))
            .collect();
        secs.push(Sec {
            section,
            symbol,
            relocs,
        });
    }

    let mut frames = Vec::new();
    let mut block_map = Vec::new();
    let mut calls = Vec::new();
    let mut windows = Vec::new();
    let mut lines = Vec::new();
    for f in &unit.fns {
        let mut g = FnGen::new(f, instrs)?;
        g.generate(unit)?;
        let out = layout(&g, unit, table)?;
        let name = Symbol::new(format!("code.{}", f.sym));
        frames.push(FrameRow {
            func: f.sym.clone(),
            bytes: g.frame_bytes(),
        });
        block_map.extend(out.block_map);
        calls.extend(out.calls);
        windows.extend(out.windows);
        lines.extend(out.lines);
        let size = out.bytes.len() as u64;
        secs.push(Sec {
            symbol: ObjSymbol {
                name: f.sym.clone(),
                section: name.clone(),
                offset: 0,
                size,
                kind: SymKind::Fn,
                binding: Binding::Global,
                root: roots.contains(&&f.sym),
            },
            section: ObjSection {
                name,
                kind: SectionKind::Code,
                place: place_sym(f.place.as_ref()),
                align: 4,
                contents: SectionContents::Bytes(out.bytes),
            },
            relocs: out.relocs,
        });
    }
    // Sections by kind in LK4 order, then declaration order (stable sort).
    secs.sort_by_key(|s| kind_rank(s.section.kind));

    let mut sections = Vec::new();
    let mut symbols = Vec::new();
    let mut relocs = Vec::new();
    for s in secs {
        let mut rs = s.relocs;
        rs.sort_by_key(|r| r.0);
        for (offset, kind, symbol, addend) in rs {
            relocs.push(ObjReloc {
                section: s.section.name.clone(),
                offset,
                kind,
                symbol,
                addend,
            });
        }
        symbols.push(s.symbol);
        sections.push(s.section);
    }
    Ok(Obj {
        unit: unit.name.clone(),
        arch: Symbol::new(ARCH),
        context: Some(unit.context.clone()),
        provenance: Provenance::FirstParty,
        sections,
        symbols,
        relocs,
        frames,
        block_map,
        calls,
        windows,
        contracts: Vec::new(),
        lines,
    })
}
