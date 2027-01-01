//! Stages 4 to 6 for a program-written body: the unit `ctx.<name>` (package WP-M2; quartzite 29.5.5).
//! `lower` (WP-M3) is the entry of the build and calls `output_ops` (crate-private: it needs a
//! compiled `FactDb`); the other functions are public so that the body tests
//! of rows 90 and 91 can reach them through `quartzite_mid::body`.
//!
//! For the slice subset (slice 2 plan 3.1) stage 4's definite assignment is immediate (every `state`
//! has an initial value) and stage 5's HAIR of a body is the list of its `mmio1` pin operations, so a
//! body goes straight to `LIR@1`:
//!
//! - a `state` of type `bool` is the item `@<unit>.state.<name>`, one byte holding 0 or 1 (`bss` when
//!   it starts `false`, else `data`), read and written by one `plain` access of `i8`;
//! - `not e` is `xor e, 1` on `i8`;
//! - `<param>.set(e)` is one `mmio1` store: the on write or the off write of the pin, chosen by
//!   `select` on `e != 0`. The two writes are the pin's `set` and `clear` sequences of its GPIO block
//!   (16.1b), each one register write, with the pin's polarity applied;
//! - `@<unit>.entry` (`() -> void`, generated) calls `@<unit>.body` (`() -> void`, the program-written
//!   function) and returns.
//!
//! Every instruction of the body carries the span of its statement and the body's `ret` the span of
//! the task item (LV7); the entry's lines carry `generated(entry)`.

use quartzite_front::{
    Access, BinOp, CmpOp, ConstItem, DivMode, Expr, FactDb, Kernel, Num, PeripheralFact, PinFact,
    RangeMode, RegisterFact, Round, SeqStep, SeqValue, SequenceFact, State, Stmt, Task, Ty,
};
use quartzite_lir::{
    ArithOp, Block, DataKind, DivOp, IcmpPred, Init, Instr, IntMode, LirData, LirFn, LirSpace,
    LirTy, LirUnit, MemClass, Op, Param, Place, ShiftBitOp, SpanPos, SpanRow, Target, Terminator,
    UnaryOp, Value,
};
use quartzite_lir::{BlockLine, Symbol};
use regolith_diag::Span;

use crate::types::{MidDefect, MidFailure};

mod call;
mod compare;
mod cost;
mod count;
mod decimal;
mod duty;
mod field;
mod fnlower;
mod latest;
pub mod model;
mod pid;
mod sense;

pub use call::{FnBind, ParamBind, ParamShape, fn_symbol, fn_unit_name};
pub use cost::{Cost, Estimate};
pub use count::CountBind;
pub use field::FieldBind;
pub(crate) use field::number_field;
pub use fnlower::{FnInput, fn_unit};
pub use latest::{LatestBind, LockRegion, Raise};

pub use sense::{Affine, SensorBind};
use sense::{Counts, face_cmp, threshold};

use model::{QUARTER_TURN, SIN_COEFF};

/// The panic site of the division rows; the reader has excluded a zero divisor, so none fires.
const DIV_SITE: u32 = 1;

/// One write of a pin operation: one `mmio1` store of `bits` width of `value` at `addr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinWrite {
    /// The register's address: the peripheral's base plus the register's offset.
    pub addr: u64,
    /// The value the sequence writes.
    pub value: u64,
    /// The register's width in bits: 8, 16 or 32.
    pub bits: u8,
}

/// What an `Output` parameter is bound to: the writes that drive it on and off, polarity applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputOps {
    /// The net, for a message.
    pub net: Symbol,
    /// The address space of the port.
    pub space: Symbol,
    /// The write of `set(true)`.
    pub on: PinWrite,
    /// The write of `set(false)`.
    pub off: PinWrite,
}

/// What a `Pwm` or `Saturating<..>` parameter is bound to (5.1a, D15): the timer claim and the
/// holding-register write of each channel, in channel order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwmBind {
    /// The parameter's index in the task.
    pub param: u32,
    /// The claim of the timer the handle's channels belong to.
    pub take: quartzite_front::PwmTake,
    /// The address and width of the `CCRn` the `duty<n>` sequence writes, per channel.
    pub writes: Vec<PinWrite>,
    /// The address space of the timer.
    pub space: Symbol,
    /// The `max:` of a `std.pwm3` group (rule 11 (b)): the bound the duty of each channel is clamped
    /// to, `None` for a single channel (N14-L461).
    pub max: Option<regolith_num::Exact>,
}

/// The input of one program context's unit.
#[derive(Debug, Clone, Copy)]
pub struct BodyInput<'a> {
    /// The unit name and context id, `ctx.<name>` (29.5.5), suffix included.
    pub unit: &'a Symbol,
    /// The task.
    pub task: &'a Task,
    /// One entry per `Output` parameter of the task, in parameter order: the `run` line's argument.
    pub outputs: &'a [OutputOps],
    /// The `Pwm` and `Saturating<..>` parameters, bound.
    pub pwms: &'a [PwmBind],
    /// The `Sensor<..>` parameters bound to a sense chain (IC-QZ bump ~7723AJF).
    pub sensors: &'a [SensorBind],
    /// The built program `fn`s a body may call (IC-QZ bump N14-L452).
    pub fns: &'a [FnBind],
    /// The `Sensor<..>` parameters bound to an encoder count (IC-QZ bump N14-L453).
    pub counts: &'a [CountBind],
    /// The `Latest<..>` parameters bound to a `shared` object (IC-QZ bump N14-L454).
    pub latest_binds: &'a [LatestBind],
    /// The `const` items, for a `.wind(<const>)` (IC-QZ bump N14-L453).
    pub consts: &'a [ConstItem],
    /// The space of the `state` items (the `frames` region's) and its `bits`.
    pub space: (&'a Symbol, u8),
    /// The period of the run line that releases the task, in seconds (IC-QZ bump N14-L459); `None`
    /// for a task with no period. A `std.control.pid` call is refused without one (lithos 4.12).
    pub period_s: Option<&'a regolith_num::Exact>,
}

fn unsupported(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Unsupported(what.into()))
}

fn code(s: &str) -> regolith_diag::Code {
    // Every code named here is a row of CODES.md; a typo is a tool defect caught by the tests.
    s.parse()
        .unwrap_or_else(|_| unreachable!("code literal {s}"))
}

fn internal(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Internal(what.into()))
}

/// The on and off writes of `pin`, looked up in `facts`: its port's row, the `set` and `clear`
/// sequences of the port's block and the registers they write.
///
/// # Errors
/// `MidDefect::Unsupported` naming a fact the slice cannot lower (a sequence that is not one register
/// write, a value outside the subset); `MidDefect::Internal` when a fact the front end bound is gone.
// Called by `lower` (WP-M3), which lands after this package.
#[allow(dead_code)]
pub(crate) fn output_ops(pin: &PinFact, facts: &FactDb) -> Result<OutputOps, MidFailure> {
    let port = facts.peripheral(&pin.port).ok_or_else(|| {
        internal(format!(
            "pin `{}`: port `{}` has no peripheral row",
            pin.pin, pin.port
        ))
    })?;
    let seq = |name: &str| {
        facts
            .sequence(&port.block, &Symbol::new(name))
            .ok_or_else(|| {
                unsupported(format!(
                    "block `{}` without a `{name}` sequence",
                    port.block
                ))
            })
    };
    let (set, clear) = (seq("set")?, seq("clear")?);
    let mut regs: Vec<RegisterFact> = Vec::new();
    for s in [set, clear] {
        for step in &s.steps {
            if let SeqStep::Write { target, .. } = step
                && let Some(r) = facts.register(&port.block, &target.reg)
            {
                regs.push(r.clone());
            }
        }
    }
    output_ops_from(pin, port, set, clear, &regs)
}

/// `output_ops` (crate-private) on facts already looked up: `registers` holds the registers of
/// `port.block` the two sequences write. Public so the body tests can state the fixture's facts as values.
///
/// # Errors
/// As `output_ops`.
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::two_releases_of_blink_store_on_then_off
pub fn output_ops_from(
    pin: &PinFact,
    port: &PeripheralFact,
    set: &SequenceFact,
    clear: &SequenceFact,
    registers: &[RegisterFact],
) -> Result<OutputOps, MidFailure> {
    let set_w = pin_write(pin, port, set, registers)?;
    let clear_w = pin_write(pin, port, clear, registers)?;
    let (on, off) = if pin.active_high {
        (set_w, clear_w)
    } else {
        (clear_w, set_w)
    };
    Ok(OutputOps {
        net: pin.net.clone(),
        space: port.space.clone(),
        on,
        off,
    })
}

/// The one register write of a pin sequence `(p, bit)`, `p` the port and `bit` the pin's bit.
fn pin_write(
    pin: &PinFact,
    port: &PeripheralFact,
    seq: &SequenceFact,
    registers: &[RegisterFact],
) -> Result<PinWrite, MidFailure> {
    let what = |s: &str| format!("sequence `{}.{}`: {s}", seq.block, seq.name);
    if seq.params.len() != 2 {
        return Err(unsupported(what(
            "a pin sequence whose parameters are not (port, bit)",
        )));
    }
    let [SeqStep::Write { target, value }] = seq.steps.as_slice() else {
        return Err(unsupported(what(
            "a pin sequence that is not one register write",
        )));
    };
    if target.param != 0 || target.field.is_some() {
        return Err(unsupported(what(
            "a pin write that is not a whole register of the port",
        )));
    }
    let reg = registers
        .iter()
        .find(|r| r.block == seq.block && r.name == target.reg)
        .ok_or_else(|| internal(what(&format!("register `{}` not found", target.reg))))?;
    let writable = match reg.access {
        Some(a) => matches!(a, Access::Rw | Access::Wo),
        None => false,
    };
    if !writable {
        return Err(unsupported(what(&format!(
            "a pin write to register `{}`, which is not a plain `rw` or `wo` register",
            reg.name
        ))));
    }
    if !matches!(reg.bits, 8 | 16 | 32) {
        return Err(unsupported(what(&format!("a {}-bit register", reg.bits))));
    }
    let v = seq_value(value, u64::from(pin.bit)).ok_or_else(|| {
        unsupported(what(
            "a pin write value outside integers, `bit`, `<<` and `+`",
        ))
    })?;
    if reg.bits < 64 && v >> reg.bits != 0 {
        return Err(internal(what(&format!(
            "value {v:#x} is wider than {} bits",
            reg.bits
        ))));
    }
    let addr = port
        .base
        .checked_add(reg.offset)
        .ok_or_else(|| internal(what("register address overflows")))?;
    Ok(PinWrite {
        addr,
        value: v,
        bits: reg.bits,
    })
}

/// A pin sequence's value with parameter 1 the pin's bit; `None` outside the subset.
fn seq_value(v: &SeqValue, bit: u64) -> Option<u64> {
    match v {
        SeqValue::Int(n) => Some(*n),
        SeqValue::Param(1) => Some(bit),
        SeqValue::Param(_)
        | SeqValue::Bool(_)
        | SeqValue::Mul(..)
        | SeqValue::And(..)
        | SeqValue::Or(..)
        | SeqValue::Not(_)
        | SeqValue::Read(_) => None,
        SeqValue::Shl(a, b) => {
            let (a, b) = (seq_value(a, bit)?, seq_value(b, bit)?);
            let b = u32::try_from(b).ok().filter(|b| *b < 64)?;
            a.checked_shl(b).filter(|r| r >> b == a)
        }
        SeqValue::Add(a, b) => seq_value(a, bit)?.checked_add(seq_value(b, bit)?),
    }
}

fn int_ty(bits: u8) -> Option<LirTy> {
    match bits {
        8 => Some(LirTy::I8),
        16 => Some(LirTy::I16),
        32 => Some(LirTy::I32),
        64 => Some(LirTy::I64),
        _ => None,
    }
}

/// The symbol of a `state` item.
#[must_use]
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::two_releases_of_blink_store_on_then_off
pub fn state_symbol(unit: &Symbol, state: &Symbol) -> Symbol {
    Symbol::new(format!("{unit}.state.{state}"))
}

/// The symbol of a unit's generated entry, `@<unit>.entry`.
#[must_use]
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::two_releases_of_blink_store_on_then_off
pub fn entry_symbol(unit: &Symbol) -> Symbol {
    Symbol::new(format!("{unit}.entry"))
}

/// The symbol of a unit's program-written function, `@<unit>.body`.
#[must_use]
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::two_releases_of_blink_store_on_then_off
pub fn body_symbol(unit: &Symbol) -> Symbol {
    Symbol::new(format!("{unit}.body"))
}

/// A block under construction: its lines, the span of each and its terminator.
struct BlockB {
    instrs: Vec<Instr>,
    spans: Vec<SpanPos>,
    term: Option<(Terminator, SpanPos)>,
}

/// What the lowering of a body reads of its task: the symbol and type of each `state`, and the
/// `Output` bindings.
struct Env<'a> {
    states: &'a [Symbol],
    tys: Vec<Ty>,
    outputs: &'a [OutputOps],
    pwms: &'a [PwmBind],
    sensors: &'a [SensorBind],
    fns: &'a [FnBind],
    counts: &'a [CountBind],
    latest_binds: &'a [LatestBind],
    consts: &'a [ConstItem],
    unit: &'a Symbol,
    /// The period of the run line (N14-L459).
    period_s: Option<&'a regolith_num::Exact>,
    /// For each parameter, its index among the `Output` parameters.
    out_ix: Vec<Option<usize>>,
}

/// One function under construction: its blocks, the next value, the span of each line and the value
/// of each `let`. A `let` is an SSA value; only a `state` lives in memory, so a join block takes no
/// block arguments.
struct FnBuilder<'a> {
    space: &'a Symbol,
    addr_ty: LirTy,
    blocks: Vec<BlockB>,
    cur: usize,
    locals: Vec<Option<Value>>,
    /// The readings bound by `let <name> = <sensor>.read() ..`: the name, the index in `Env::sensors`
    /// and the counts.
    reads: Vec<(Symbol, usize, Value)>,
    /// The wound angles bound by `let <name> = <count>.read().wind(<k>)`: the name and the `u16`.
    angles: Vec<(Symbol, Value)>,
    /// The values of `let <name> = <latest>.get() ..`: the name, the word and the `Latest` parameter.
    latest: Vec<(Symbol, Value, u32)>,
    /// The call results of `let <name> = <fn>(..)`: the name, the result block and the index of
    /// the callee in `Env::fns`.
    results: Vec<(Symbol, Symbol, usize)>,
    /// The bound number values (a `pid` result): the name, the word and its scale (N14-L462).
    scalars: Vec<(Symbol, Value, FieldBind)>,
    /// The result blocks of the calls of built `fn`s, `bss` items of the unit.
    blocks_data: Vec<LirData>,
    next: u32,
    /// The masked regions of the body (N14-L468), in source order.
    regions: Vec<LockRegion>,
    /// The masked regions open at the current point, outermost first: the value each `mask_raise`
    /// read, which an exit of the body must restore (innermost first) before its `ret`.
    open: Vec<Value>,
}

/// The `LIR` type of a body value: `i8` for a `bool`, `i32` for a number.
const fn lir_ty(t: Ty) -> LirTy {
    match t {
        Ty::Bool => LirTy::I8,
        Ty::Num(_) => LirTy::I32,
    }
}

/// Bytes of a state of type `t`.
const fn state_bytes(t: Ty) -> u64 {
    match t {
        Ty::Bool => 1,
        Ty::Num(_) => 4,
    }
}

impl<'a> FnBuilder<'a> {
    /// An empty builder over `space`, with `locals` slots for the `let`s.
    fn new(space: &'a Symbol, addr_ty: LirTy, locals: usize) -> Self {
        FnBuilder {
            space,
            addr_ty,
            blocks: Vec::new(),
            cur: 0,
            locals: vec![None; locals],
            reads: Vec::new(),
            angles: Vec::new(),
            latest: Vec::new(),
            results: Vec::new(),
            scalars: Vec::new(),
            blocks_data: Vec::new(),
            next: 0,
            regions: Vec::new(),
            open: Vec::new(),
        }
    }
}

impl FnBuilder<'_> {
    fn block(&mut self) -> &mut BlockB {
        &mut self.blocks[self.cur]
    }

    fn new_block(&mut self) -> usize {
        self.blocks.push(BlockB {
            instrs: Vec::new(),
            spans: Vec::new(),
            term: None,
        });
        self.blocks.len() - 1
    }

    /// Ends the current block with `term`, then continues in `next` when given.
    fn end(&mut self, term: Terminator, at: &SpanPos) {
        self.block().term = Some((term, at.clone()));
    }

    fn def(&mut self, ty: LirTy, op: Op, at: &SpanPos) -> Value {
        let v = Value(self.next);
        self.next += 1;
        let b = self.block();
        b.instrs.push(Instr {
            result: Some(Param { value: v, ty }),
            op,
        });
        b.spans.push(at.clone());
        v
    }

    fn effect(&mut self, op: Op, at: &SpanPos) {
        let b = self.block();
        b.instrs.push(Instr { result: None, op });
        b.spans.push(at.clone());
    }

    fn iconst(&mut self, ty: LirTy, n: u64, at: &SpanPos) -> Value {
        self.def(ty, Op::Iconst(i128::from(n)), at)
    }

    fn word(&mut self, n: i64, at: &SpanPos) -> Value {
        // a `u32` literal past `i32::MAX` is the same 32 bits read as a signed word (N14-L484)
        let n = match u32::try_from(n) {
            Ok(u) if i32::try_from(u).is_err() => i64::from(i32::from_ne_bytes(u.to_ne_bytes())),
            _ => n,
        };
        self.def(LirTy::I32, Op::Iconst(i128::from(n)), at)
    }

    fn arith(&mut self, op: ArithOp, a: Value, b: Value, at: &SpanPos) -> Value {
        self.def(
            LirTy::I32,
            Op::Arith {
                op,
                mode: IntMode::Wrap,
                a,
                b,
                site: None,
            },
            at,
        )
    }

    // frob:accept DUP002 because="the one-line builders def an Op with a fixed type; the match is in shape only, each names its own op and type, and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    fn bits(&mut self, op: ShiftBitOp, a: Value, n: i64, at: &SpanPos) -> Value {
        let b = self.word(n, at);
        self.def(LirTy::I32, Op::Bits { op, a, b }, at)
    }

    // frob:accept DUP004 because="a one-line builder of one Op beside bitv; the match is in shape only, the ops differ, and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    fn icmp(&mut self, pred: IcmpPred, a: Value, b: Value, at: &SpanPos) -> Value {
        self.def(LirTy::I1, Op::Icmp { pred, a, b }, at)
    }

    fn select(&mut self, c: Value, a: Value, b: Value, at: &SpanPos) -> Value {
        self.def(LirTy::I32, Op::Select { cond: c, a, b }, at)
    }

    fn bitv(&mut self, op: ShiftBitOp, a: Value, b: Value, at: &SpanPos) -> Value {
        self.def(LirTy::I32, Op::Bits { op, a, b }, at)
    }

    /// Truncating `sdiv` and `srem` of `a` by `b`; the reader has shown `b` is not zero, so the
    /// trap never fires (the thumb row still guards it, lithos D9).
    fn trunc_div(&mut self, a: Value, b: Value, at: &SpanPos) -> (Value, Value) {
        let q = self.def(
            LirTy::I32,
            Op::Div {
                op: DivOp::Sdiv,
                a,
                b,
                site: DIV_SITE,
            },
            at,
        );
        let r = self.def(
            LirTy::I32,
            Op::Div {
                op: DivOp::Srem,
                a,
                b,
                site: DIV_SITE,
            },
            at,
        );
        (q, r)
    }

    /// The sign mask (`-1` or `0`) of `x ^ y`: set where the signs of `x` and `y` differ.
    fn differ(&mut self, x: Value, y: Value, at: &SpanPos) -> Value {
        let x = self.bitv(ShiftBitOp::Xor, x, y, at);
        self.bits(ShiftBitOp::Ashr, x, 31, at)
    }

    // frob:accept DUP002 because="the compare-select-shift steps of sign_split, isqrt and sin_q15 share a shape only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    /// The `differ` mask of a non-zero remainder `r` and the divisor `b`, `fill` (a word whose sign
    /// is the mask) where `r` is zero: `-1` where the signs differ, else `0` for a `0` fill.
    fn sign_split(&mut self, r: Value, b: Value, fill: i64, at: &SpanPos) -> Value {
        let zero = self.word(0, at);
        let fill = self.word(fill, at);
        let x = self.bitv(ShiftBitOp::Xor, r, b, at);
        let nz = self.icmp(IcmpPred::Ne, r, zero, at);
        let x = self.select(nz, x, fill, at);
        self.bits(ShiftBitOp::Ashr, x, 31, at)
    }

    /// `(a << shift) / b` rounded by `mode`: `sdiv` and `srem` corrected from the truncation.
    #[allow(clippy::many_single_char_names)] // dividend, divisor, quotient, remainder
    fn divide(&mut self, mode: DivMode, a: Value, b: Value, shift: u8, at: &SpanPos) -> Value {
        let a = if shift == 0 {
            a
        } else {
            self.bits(ShiftBitOp::Shl, a, i64::from(shift), at)
        };
        let (q, r) = self.trunc_div(a, b, at);
        match mode {
            // truncation is one too high when the exact quotient is negative and inexact
            DivMode::Floor => {
                let adj = self.sign_split(r, b, 0, at);
                self.arith(ArithOp::Add, q, adj, at)
            }
            // ... and one too low when it is positive and inexact
            DivMode::Ceil => {
                let adj = self.sign_split(r, b, -1, at);
                let one = self.word(1, at);
                let q = self.arith(ArithOp::Add, q, one, at);
                self.arith(ArithOp::Add, q, adj, at)
            }
            // away from zero when `|b| <= 2 |r|` (unsigned; `|b|` may be 2^31)
            DivMode::Nearest => {
                let zero = self.word(0, at);
                let ar = self.abs(r, at);
                let ab = self.abs(b, at);
                let twice = self.bits(ShiftBitOp::Shl, ar, 1, at);
                let away = self.icmp(IcmpPred::Ule, ab, twice, at);
                self.step_away(q, (a, b), (away, zero), at)
            }
        }
    }

    /// `a / b` to the nearest whole number, a tie to the even one (`.round_even`): the truncating
    /// quotient, moved one toward the true quotient when the remainder is above half of `b` or at
    /// half with an odd quotient.
    // frob:accept DUP002 because="the compare-select steps of the exact-division, root, sine and abs helpers share a shape with the pid lowering only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    fn round_even_div(&mut self, a: Value, b: Value, at: &SpanPos) -> Value {
        let (q, r) = self.trunc_div(a, b, at);
        let zero = self.word(0, at);
        let one = self.word(1, at);
        let ar = self.abs(r, at);
        let ab = self.abs(b, at);
        let twice = self.bits(ShiftBitOp::Shl, ar, 1, at);
        let above = self.icmp(IcmpPred::Ult, ab, twice, at);
        let tie = self.icmp(IcmpPred::Eq, ab, twice, at);
        let odd = self.bitv(ShiftBitOp::And, q, one, at);
        let tie_odd = self.select(tie, odd, zero, at);
        let take = self.select(above, one, tie_odd, at);
        let away = self.icmp(IcmpPred::Ne, take, zero, at);
        self.step_away(q, (a, b), (away, zero), at)
    }

    /// `q`, moved one away from zero (toward the true quotient of `a / b`) when `away` holds.
    fn step_away(
        &mut self,
        q: Value,
        ab: (Value, Value),
        (away, zero): (Value, Value),
        at: &SpanPos,
    ) -> Value {
        let signs = self.differ(ab.0, ab.1, at);
        let dir = self.bits(ShiftBitOp::Shl, signs, 1, at);
        let one = self.word(1, at);
        let dir = self.arith(ArithOp::Add, dir, one, at);
        let adj = self.select(away, dir, zero, at);
        self.arith(ArithOp::Add, q, adj, at)
    }

    /// `a % b`, the floor modulo: `srem` plus `b` when the signs differ.
    fn floor_mod(&mut self, a: Value, b: Value, at: &SpanPos) -> Value {
        let (_, r) = self.trunc_div(a, b, at);
        let split = self.sign_split(r, b, 0, at);
        let fix = self.bitv(ShiftBitOp::And, split, b, at);
        self.arith(ArithOp::Add, r, fix, at)
    }

    /// `floor(sqrt(v << shift))` of an unsigned 32-bit value: the digit-by-digit square root, its
    /// 16 steps unrolled, so the cycle bound is the straight-line count (no loop to bound).
    // frob:accept DUP002 because="the compare-select steps of the exact-division, root, sine and abs helpers share a shape with the pid lowering only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    fn isqrt(&mut self, v: Value, shift: u8, at: &SpanPos) -> Value {
        let mut x = if shift == 0 {
            v
        } else {
            self.bits(ShiftBitOp::Shl, v, i64::from(shift), at)
        };
        let mut res = self.word(0, at);
        for step in 0..16 {
            let bit = self.word(1 << (30 - 2 * step), at);
            let t = self.arith(ArithOp::Add, res, bit, at);
            let ge = self.icmp(IcmpPred::Ule, t, x, at);
            let rest = self.arith(ArithOp::Sub, x, t, at);
            x = self.select(ge, rest, x, at);
            let half = self.bits(ShiftBitOp::Lshr, res, 1, at);
            let up = self.arith(ArithOp::Add, half, bit, at);
            res = self.select(ge, up, half, at);
        }
        res
    }

    /// `sin` of a `rot2<u16>` angle (65536 to the turn) in Q15: the quadrant folds the angle to a
    /// quarter wave `x` in 0..=16384, and an odd Horner polynomial (coefficients in Q16, one rounded
    /// shift per step) gives `sin(pi/2 * x / 16384)`. The error against the exact sine is at most
    /// 2 LSB (2^-14); `sin_error_bound` in the tests measures it over all 65536 angles.
    // frob:accept DUP002 because="the compare-select steps of the exact-division, root, sine and abs helpers share a shape with the pid lowering only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    fn sin_q15(&mut self, theta: Value, at: &SpanPos) -> Value {
        let mask = self.word(0x3FFF, at);
        let zero = self.word(0, at);
        let low = self.bitv(ShiftBitOp::And, theta, mask, at);
        let quadrant = self.bits(ShiftBitOp::Lshr, theta, 14, at);
        let one = self.word(1, at);
        let odd = self.bitv(ShiftBitOp::And, quadrant, one, at);
        let turn = self.word(QUARTER_TURN, at);
        let mirrored = self.arith(ArithOp::Sub, turn, low, at);
        let is_odd = self.icmp(IcmpPred::Ne, odd, zero, at);
        let x = self.select(is_odd, mirrored, low, at);
        // u2 = x^2 in Q14
        let sq = self.arith(ArithOp::Mul, x, x, at);
        let u2 = self.round_shift(sq, 14, at);
        let mut t = self.word(SIN_COEFF[3], at);
        for c in SIN_COEFF[..3].iter().rev() {
            let p = self.arith(ArithOp::Mul, u2, t, at);
            let p = self.round_shift(p, 14, at);
            let c = self.word(*c, at);
            t = self.arith(ArithOp::Add, c, p, at);
        }
        let p = self.arith(ArithOp::Mul, x, t, at);
        let r = self.round_shift(p, 15, at);
        let negative = self.bits(ShiftBitOp::Lshr, theta, 15, at);
        let flip = self.icmp(IcmpPred::Ne, negative, zero, at);
        let neg = self.arith(ArithOp::Sub, zero, r, at);
        self.select(flip, neg, r, at)
    }

    /// `(v + 2^(n-1)) >> n`, arithmetic.
    fn round_shift(&mut self, v: Value, n: u8, at: &SpanPos) -> Value {
        let half = self.word(1 << (n - 1), at);
        let v = self.arith(ArithOp::Add, v, half, at);
        self.bits(ShiftBitOp::Ashr, v, i64::from(n), at)
    }

    // frob:accept DUP002 because="the compare-select steps of the exact-division, root, sine and abs helpers share a shape with the pid lowering only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    fn abs(&mut self, v: Value, at: &SpanPos) -> Value {
        let zero = self.word(0, at);
        let neg = self.arith(ArithOp::Sub, zero, v, at);
        let below = self.icmp(IcmpPred::Slt, v, zero, at);
        self.select(below, neg, v, at)
    }

    /// `not e` (xor with 1), `a and b` and `a or b` (bit-and, bit-or of the two 0/1 words), both as an `i8`.
    fn logic(&mut self, e: &Expr, env: &Env<'_>, at: &SpanPos) -> Result<Value, MidFailure> {
        let (op, a, b) = match e {
            Expr::Not(inner) => {
                let (v, one) = (self.expr(inner, env, at)?, self.iconst(LirTy::I8, 1, at));
                (ShiftBitOp::Xor, v, one)
            }
            Expr::And(a, b) | Expr::Or(a, b) => {
                let op = if matches!(e, Expr::Or(..)) {
                    ShiftBitOp::Or
                } else {
                    ShiftBitOp::And
                };
                (op, self.expr(a, env, at)?, self.expr(b, env, at)?)
            }
            _ => return Err(internal("a logic operator expected".to_owned())),
        };
        Ok(self.def(LirTy::I8, Op::Bits { op, a, b }, at))
    }

    /// `e` as an `i8` holding 0 or 1, or as an `i32` for a number.
    fn expr(&mut self, e: &Expr, env: &Env<'_>, at: &SpanPos) -> Result<Value, MidFailure> {
        Ok(match e {
            Expr::Bool(b) => self.iconst(LirTy::I8, u64::from(*b), at),
            Expr::Const(m) => self.word(*m, at),
            Expr::State(i) => {
                let sym = state_at(env.states, *i)?;
                let ty = lir_ty(state_ty(env, *i)?);
                let a = self.def(self.addr_ty, Op::Addr { sym, offset: 0 }, at);
                self.def(ty, self.load(a), at)
            }
            Expr::Local(i) => usize::try_from(*i)
                .ok()
                .and_then(|i| self.locals.get(i).copied().flatten())
                .ok_or_else(|| internal(format!("local {i} read before its `let`")))?,
            Expr::Not(_) | Expr::And(..) | Expr::Or(..) => self.logic(e, env, at)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.expr(a, env, at)?, self.expr(b, env, at)?);
                let op = match op {
                    BinOp::Add => ArithOp::Add,
                    BinOp::Sub => ArithOp::Sub,
                    BinOp::Mul => ArithOp::Mul,
                };
                self.arith(op, a, b, at)
            }
            Expr::Div {
                mode,
                num,
                den,
                shift,
            } => {
                let (a, b) = (self.expr(num, env, at)?, self.expr(den, env, at)?);
                self.divide(*mode, a, b, *shift, at)
            }
            Expr::Rem(a, b) => {
                let (a, b) = (self.expr(a, env, at)?, self.expr(b, env, at)?);
                self.floor_mod(a, b, at)
            }
            Expr::Kernel(k, arg) => {
                let v = self.expr(arg, env, at)?;
                match k {
                    Kernel::Sqrt { shift } => self.isqrt(v, *shift, at),
                    Kernel::Sin => self.sin_q15(v, at),
                    Kernel::Cos => {
                        let quarter = self.word(QUARTER_TURN, at);
                        let turned = self.arith(ArithOp::Add, v, quarter, at);
                        let full = self.word(0xFFFF, at);
                        let turned = self.bitv(ShiftBitOp::And, turned, full, at);
                        self.sin_q15(turned, at)
                    }
                }
            }
            Expr::Neg(inner) => {
                let (v, zero) = (self.expr(inner, env, at)?, self.word(0, at));
                self.arith(ArithOp::Sub, zero, v, at)
            }
            Expr::Cmp(op, a, b) | Expr::CmpU(op, a, b) => {
                let (a, b) = (self.expr(a, env, at)?, self.expr(b, env, at)?);
                let (lt, le) = if matches!(e, Expr::CmpU(..)) {
                    (IcmpPred::Ult, IcmpPred::Ule)
                } else {
                    (IcmpPred::Slt, IcmpPred::Sle)
                };
                let (pred, a, b) = match op {
                    CmpOp::Eq => (IcmpPred::Eq, a, b),
                    CmpOp::Ne => (IcmpPred::Ne, a, b),
                    CmpOp::Lt => (lt, a, b),
                    CmpOp::Le => (le, a, b),
                    CmpOp::Gt => (lt, b, a),
                    CmpOp::Ge => (le, b, a),
                };
                let c = self.icmp(pred, a, b, at);
                let (one, zero) = (self.iconst(LirTy::I8, 1, at), self.iconst(LirTy::I8, 0, at));
                self.def(
                    LirTy::I8,
                    Op::Select {
                        cond: c,
                        a: one,
                        b: zero,
                    },
                    at,
                )
            }
            Expr::Shared { param, ty } => self.shared_read(env, *param, *ty, at)?,
            Expr::Conv {
                value,
                from,
                to,
                round,
                range,
            } => {
                let v = self.expr(value, env, at)?;
                self.convert(v, *from, *to, *round, *range, at)?
            }
        })
    }

    /// `v` of type `from` at the scale and interval of `to`: scale, then the range word.
    fn convert(
        &mut self,
        v: Value,
        from: Num,
        to: Num,
        round: Option<Round>,
        range: Option<RangeMode>,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        if from.dec != 0 || to.dec != 0 {
            return self.convert_decimal(v, from, to, round, range, at);
        }
        let mut v = v;
        if to.frac < from.frac {
            let d = i64::from(from.frac - to.frac);
            let p = 1_i64 << d;
            let round = round.unwrap_or(Round::Floor);
            if round != Round::Floor && from.hi + p > i64::from(i32::MAX) {
                return Err(unsupported(
                    "a rounding conversion of a value near the i32 limit",
                ));
            }
            v = match round {
                Round::Floor => v,
                Round::Ceil => {
                    let k = self.word(p - 1, at);
                    self.arith(ArithOp::Add, v, k, at)
                }
                Round::Trunc => {
                    let sign = self.bits(ShiftBitOp::Ashr, v, 31, at);
                    let k = self.word(p - 1, at);
                    let bias = self.def(
                        LirTy::I32,
                        Op::Bits {
                            op: ShiftBitOp::And,
                            a: sign,
                            b: k,
                        },
                        at,
                    );
                    self.arith(ArithOp::Add, v, bias, at)
                }
                Round::Nearest => {
                    // ties away from zero: add half, less one when negative
                    let sign = self.bits(ShiftBitOp::Ashr, v, 31, at);
                    let k = self.word(p / 2, at);
                    let up = self.arith(ArithOp::Add, v, k, at);
                    self.arith(ArithOp::Add, up, sign, at)
                }
            };
            v = self.bits(ShiftBitOp::Ashr, v, d, at);
        } else if to.frac > from.frac {
            v = self.bits(ShiftBitOp::Shl, v, i64::from(to.frac - from.frac), at);
        }
        self.range_word(v, from, to, range, at)
    }

    /// The range word of a conversion: `v` is already at the scale of `to` and lies in the
    /// interval `from` (scaled); saturate it into `to`, wrap it, or leave it when no word is written.
    fn range_word(
        &mut self,
        v: Value,
        from: Num,
        to: Num,
        range: Option<RangeMode>,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        let mut v = v;
        let Some(range) = range else {
            return Ok(v);
        };
        match range {
            RangeMode::Sat => {
                // a word of 32 unsigned bits (`u32`) orders with `Ult`, and a bound it cannot cross
                // is not tested: the signed test of `hi` as a word would read `u32::MAX` as -1
                let unsigned = from.hi > i64::from(i32::MAX);
                let wide = unsigned || to.hi > i64::from(i32::MAX);
                let lt = if unsigned {
                    IcmpPred::Ult
                } else {
                    IcmpPred::Slt
                };
                let (lo, hi) = (self.word(to.lo, at), self.word(to.hi, at));
                if !wide || from.lo < to.lo {
                    let below = self.icmp(lt, v, lo, at);
                    v = self.select(below, lo, v, at);
                }
                if !wide || from.hi > to.hi {
                    let above = self.icmp(lt, hi, v, at);
                    v = self.select(above, hi, v, at);
                }
            }
            RangeMode::Wrap => {
                let width = [8_u32, 16, 32]
                    .into_iter()
                    .find(|w| {
                        if to.lo < 0 {
                            to.lo == -(1_i64 << (w - 1)) && to.hi == (1_i64 << (w - 1)) - 1
                        } else {
                            to.lo == 0 && to.hi == (1_i64 << w) - 1
                        }
                    })
                    .ok_or_else(|| {
                        unsupported("a wrap into an interval that is no machine width")
                    })?;
                if width < 32 {
                    if to.lo < 0 {
                        let s = i64::from(32 - width);
                        v = self.bits(ShiftBitOp::Shl, v, s, at);
                        v = self.bits(ShiftBitOp::Ashr, v, s, at);
                    } else {
                        let m = self.word(to.hi, at);
                        v = self.def(
                            LirTy::I32,
                            Op::Bits {
                                op: ShiftBitOp::And,
                                a: v,
                                b: m,
                            },
                            at,
                        );
                    }
                }
            }
        }
        Ok(v)
    }

    /// `<state> = e;`: one `plain` store of the state's width.
    fn assign(
        &mut self,
        state: u32,
        e: &Expr,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let v = self.expr(e, env, at)?;
        let sym = state_at(env.states, state)?;
        let a = self.def(self.addr_ty, Op::Addr { sym, offset: 0 }, at);
        let space = self.space.clone();
        self.effect(
            Op::Store {
                space,
                class: MemClass::Plain,
                addr: a,
                value: v,
            },
            at,
        );
        Ok(())
    }

    /// `<param>.set(e);`: one `mmio1` store, the on or the off write chosen by `e != 0`.
    fn pin_set(
        &mut self,
        o: &OutputOps,
        e: &Expr,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        if o.on.bits != o.off.bits {
            return Err(unsupported(format!(
                "pin of net `{}` whose on and off writes differ in width",
                o.net
            )));
        }
        let vty = int_ty(o.on.bits)
            .ok_or_else(|| unsupported(format!("a {}-bit pin write", o.on.bits)))?;
        let addr_ty = self.addr_ty;
        let v = self.expr(e, env, at)?;
        let zero = self.iconst(LirTy::I8, 0, at);
        let c = self.icmp(IcmpPred::Ne, v, zero, at);
        let on = self.iconst(vty, o.on.value, at);
        let off = self.iconst(vty, o.off.value, at);
        let val = self.def(
            vty,
            Op::Select {
                cond: c,
                a: on,
                b: off,
            },
            at,
        );
        let addr = if o.on.addr == o.off.addr {
            self.iconst(addr_ty, o.on.addr, at)
        } else {
            let a_on = self.iconst(addr_ty, o.on.addr, at);
            let a_off = self.iconst(addr_ty, o.off.addr, at);
            self.def(
                addr_ty,
                Op::Select {
                    cond: c,
                    a: a_on,
                    b: a_off,
                },
                at,
            )
        };
        let space = self.space.clone();
        self.effect(
            Op::Store {
                space,
                class: MemClass::Mmio1,
                addr,
                value: val,
            },
            at,
        );
        Ok(())
    }

    /// `<param>.duty(<ratio>) commit at <timer>.update;`: one whole-register `mmio1` store of the
    /// compare value to the holding register of the channel (D15, N14-Q293). A literal is converted
    /// here by rule 9; a computed duty is the body model of the calls, not yet lowered.
    fn duty(
        &mut self,
        bind: &PwmBind,
        value: &quartzite_front::Rich,
        env: &Env<'_>,
        at: &SpanPos,
        span: &regolith_diag::Span,
        task: &Task,
    ) -> Result<(), MidFailure> {
        let (quartzite_front::Rich::Ratio(r), [w]) = (value, bind.writes.as_slice()) else {
            return self.duty_group(bind, value, env, (at, span), task);
        };
        let cmp = quartzite_front::items::duty_compare(r, &bind.take)
            .map_err(|_| internal("a duty ratio outside the compare range"))?;
        let vty = int_ty(w.bits).ok_or_else(|| unsupported(format!("a {}-bit CCR", w.bits)))?;
        let addr_ty = self.addr_ty;
        let addr = self.iconst(addr_ty, w.addr, at);
        let val = self.iconst(vty, u64::from(cmp), at);
        let space = self.space.clone();
        self.effect(
            Op::Store {
                space,
                class: MemClass::Mmio1,
                addr,
                value: val,
            },
            at,
        );
        Ok(())
    }

    /// The statements in order; an `if` opens a then block, an else block and a join block.
    fn stmts(&mut self, body: &[Stmt], env: &Env<'_>, task: &Task) -> Result<(), MidFailure> {
        for stmt in body {
            match stmt {
                Stmt::Assign { state, value, span } => {
                    self.assign(*state, value, env, &source(span))?;
                }
                Stmt::PinSet { param, value, span } => {
                    let o = usize::try_from(*param)
                        .ok()
                        .and_then(|i| env.out_ix.get(i).copied().flatten())
                        .and_then(|i| env.outputs.get(i))
                        .ok_or_else(|| {
                            internal(format!("task `{}`: parameter {param} unbound", task.name))
                        })?;
                    self.pin_set(o, value, env, &source(span))?;
                }
                Stmt::Let { local, value, span } => {
                    let v = self.expr(value, env, &source(span))?;
                    let slot = usize::try_from(*local)
                        .ok()
                        .and_then(|i| self.locals.get_mut(i))
                        .ok_or_else(|| {
                            internal(format!("local {local} out of the task's locals"))
                        })?;
                    *slot = Some(v);
                }
                Stmt::If {
                    cond,
                    then,
                    els,
                    span,
                } => {
                    let at = source(span);
                    let v = self.expr(cond, env, &at)?;
                    let zero = self.iconst(LirTy::I8, 0, &at);
                    let c = self.icmp(IcmpPred::Ne, v, zero, &at);
                    self.arms(c, (then.as_slice(), els.as_slice()), &at, env, task)?;
                }
                Stmt::Duty {
                    param, value, span, ..
                } => {
                    let bind = env.pwms.iter().find(|b| b.param == *param).ok_or_else(|| {
                        internal(format!("task `{}`: parameter {param} unbound", task.name))
                    })?;
                    self.duty(bind, value, env, &source(span), span, task)?;
                }
                Stmt::SharedWrite { param, value, span } => {
                    let l = latest::find(env, *param, task.name.as_str(), &Symbol::new("write"))?;
                    self.shared_write(l, value, env, &source(span))?;
                }
                Stmt::Lock {
                    param,
                    body,
                    budget_s,
                    span,
                } => {
                    let l = latest::find(env, *param, task.name.as_str(), &Symbol::new("lock"))?;
                    self.lock(l, (body, budget_s.as_ref(), span), env, task)?;
                }
                Stmt::Branch {
                    cond,
                    then,
                    els,
                    span,
                } => {
                    let at = source(span);
                    let c = self.face_condition(cond, env, task, &at)?;
                    self.arms(c, (then.as_slice(), els.as_slice()), &at, env, task)?;
                }
                Stmt::Bind {
                    name, value, span, ..
                } => self.bind(name, value, env, task, &source(span))?,
                Stmt::Return { span } => {
                    // the code after a `return;` is unreachable: it goes to a block nothing enters
                    self.ret_from_regions(&source(span));
                }
                Stmt::Call { callee, .. } | Stmt::Match { callee, .. } => {
                    return Err(unsupported(format!(
                        "task `{}`: the call of `{callee}` is read and not lowered",
                        task.name
                    )));
                }
                Stmt::BoardPath { path, .. } => {
                    return Err(internal(format!(
                        "task `{}`: `{path}` reached stage 4 (stage 3 raises Q34018)",
                        task.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// `br c` into a then block and an else block, both ending in a join block that follows.
    fn arms(
        &mut self,
        c: Value,
        (then, els): (&[Stmt], &[Stmt]),
        at: &SpanPos,
        env: &Env<'_>,
        task: &Task,
    ) -> Result<(), MidFailure> {
        let (then_b, join) = (self.new_block(), self.new_block());
        let else_b = if els.is_empty() {
            join
        } else {
            self.new_block()
        };
        let target = |b: usize| Target {
            block: u32::try_from(b).unwrap_or(u32::MAX),
            args: Vec::new(),
        };
        self.end(
            Terminator::Br {
                cond: c,
                then: target(then_b),
                otherwise: target(else_b),
            },
            at,
        );
        for (arm, b) in [(then, then_b), (els, else_b)] {
            if b == join {
                continue;
            }
            self.cur = b;
            self.stmts(arm, env, task)?;
            self.end(Terminator::Jump(target(join)), at);
        }
        self.cur = join;
        Ok(())
    }

    /// `let <name> = <sensor>.read() catch return;`: one load of the block's result register, with
    /// no wait and no timeout in a context a conversion releases (N14-Q290), so `catch` is removed.
    fn bind(
        &mut self,
        name: &Symbol,
        value: &quartzite_front::Rich,
        env: &Env<'_>,
        task: &Task,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        use quartzite_front::Rich;
        let read = match value {
            Rich::OrReturn(inner) => &**inner,
            other => other,
        };
        if let Rich::Call { callee, args } = read {
            if callee.as_str() == pid::CALLEE {
                return self.pid_call(name, args, env, task, at);
            }
            return self.call(name, callee, args, env, task.name.as_str(), at);
        }
        if let Rich::Get { param } = read {
            let l = latest::find(env, *param, task.name.as_str(), name)?;
            return self.latest_get(name, l, at);
        }
        if matches!(read, Rich::Wind { .. }) {
            return self.wound_angle(name, read, env, task.name.as_str(), at);
        }
        let Rich::Read { param } = read else {
            return Err(unsupported(format!(
                "task `{}`: the value `{name}` of a shared object or a call is not lowered",
                task.name
            )));
        };
        let ix = env
            .sensors
            .iter()
            .position(|s| s.param == *param)
            .ok_or_else(|| {
                unsupported(format!(
                    "task `{}`: `{name}` reads parameter {param}, which is no sensor bound to a \
                     sense chain",
                    task.name
                ))
            })?;
        let counts = self.counts(&env.sensors[ix], at)?;
        self.reads.push((name.clone(), ix, counts));
        Ok(())
    }

    /// One load of the `bits`-wide register at `addr`, zero-extended to an `i32`.
    fn mmio_word(&mut self, addr: u64, bits: u8, at: &SpanPos) -> Result<Value, MidFailure> {
        let ty = int_ty(bits).ok_or_else(|| unsupported(format!("a {bits}-bit register")))?;
        let addr_ty = self.addr_ty;
        let addr = self.iconst(addr_ty, addr, at);
        let class = MemClass::Mmio1;
        let space = self.space.clone();
        let v = self.def(ty, Op::Load { space, class, addr }, at);
        if ty == LirTy::I32 {
            return Ok(v);
        }
        let op = Op::Unary {
            op: UnaryOp::Zext,
            a: v,
            site: None,
        };
        Ok(self.def(LirTy::I32, op, at))
    }

    /// The counts of `s`: the field of its result register, as an `i32`.
    fn counts(&mut self, s: &SensorBind, at: &SpanPos) -> Result<Value, MidFailure> {
        let mut v = self.mmio_word(s.addr, s.reg_bits, at)?;
        if s.shift > 0 {
            v = self.bits(ShiftBitOp::Lshr, v, i64::from(s.shift), at);
        }
        if s.width < 32 && u16::from(s.shift) + u16::from(s.width) < u16::from(s.reg_bits) {
            let mask = self.word((1_i64 << s.width) - 1, at);
            v = self.bitv(ShiftBitOp::And, v, mask, at);
        }
        Ok(v)
    }

    /// A branch on `<v>.hi <op> <quantity>` or `<v>.lo <op> <quantity>`: a comparison of the counts
    /// of `v` with the count at which the face crosses the quantity (N14-Q290).
    fn face_condition(
        &mut self,
        cond: &quartzite_front::Rich,
        env: &Env<'_>,
        task: &Task,
        at: &SpanPos,
    ) -> Result<Value, MidFailure> {
        let refuse = |why: String| unsupported(format!("task `{}`: {why}", task.name));
        if compare::is_plain(cond) {
            return self.plain_condition(cond, env, task.name.as_str(), at);
        }
        let cmp = face_cmp(cond, env.consts).map_err(&refuse)?;
        let (_, ix, counts) = self
            .reads
            .iter()
            .find(|(n, _, _)| n == cmp.name)
            .cloned()
            .ok_or_else(|| refuse(format!("`{}` is no reading of a sensor", cmp.name)))?;
        let bind = env
            .sensors
            .get(ix)
            .ok_or_else(|| internal("a reading of an unbound sensor"))?;
        let want = threshold(bind, &cmp).map_err(&refuse)?;
        let (pred, n) = match want {
            Counts::AtLeast(n) => (IcmpPred::Ule, n),
            Counts::Below(n) => (IcmpPred::Ult, n),
            Counts::Always | Counts::Never => {
                let zero = self.word(0, at);
                let pred = if want == Counts::Always {
                    IcmpPred::Eq
                } else {
                    IcmpPred::Ne
                };
                return Ok(self.icmp(pred, zero, zero, at));
            }
        };
        let k = self.word(
            i64::try_from(n).map_err(|_| internal("a count above i64"))?,
            at,
        );
        Ok(match pred {
            // `n <= c` is `c >= n`.
            IcmpPred::Ule => self.icmp(IcmpPred::Ule, k, counts, at),
            _ => self.icmp(IcmpPred::Ult, counts, k, at),
        })
    }

    fn load(&self, addr: Value) -> Op {
        Op::Load {
            space: self.space.clone(),
            class: MemClass::Plain,
            addr,
        }
    }
}

fn state_ty(env: &Env<'_>, i: u32) -> Result<Ty, MidFailure> {
    usize::try_from(i)
        .ok()
        .and_then(|i| env.tys.get(i))
        .copied()
        .ok_or_else(|| internal(format!("state index {i} out of the task's states")))
}

fn state_at(states: &[Symbol], i: u32) -> Result<Symbol, MidFailure> {
    usize::try_from(i)
        .ok()
        .and_then(|i| states.get(i))
        .cloned()
        .ok_or_else(|| internal(format!("state index {i} out of the task's states")))
}

fn source(s: &Span) -> SpanPos {
    SpanPos::Source {
        path: s.file.clone(),
        line: s.line,
        col: s.col,
    }
}

/// For each parameter of `task`, its index among the `Output` parameters.
fn output_index(task: &Task) -> Vec<Option<usize>> {
    let mut next = 0;
    task.params
        .iter()
        .map(|p| {
            (p.ty == quartzite_front::ParamTy::Output).then(|| {
                next += 1;
                next - 1
            })
        })
        .collect()
}

/// The unit `ctx.<name>` of one program context (29.5.5): the `state` items, `@<unit>.entry` and
/// `@<unit>.body`, and a `span` row for every instruction.
///
/// # Errors
/// `MidDefect::Unsupported` naming a construct outside the subset (a pin in a second address space, a
/// space or register width `LIR@1` has no type for); `MidDefect::Internal` when the input breaks an
/// invariant of the front end (an index out of range, an output per parameter missing).
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::every_body_instruction_has_a_source_span
pub fn task_unit(input: &BodyInput<'_>) -> Result<LirUnit, MidFailure> {
    task_unit_regions(input).map(|(u, _)| u)
}

/// [`task_unit`] and the masked regions of the body, in source order (IC-QZ bump N14-L468,
/// additive): each `lock` that raises the ceiling states its estimate for the build report.
///
/// # Errors
/// As [`task_unit`]; and [`MidFailure::User`] `Q64501 budget_estimate_exceeded` for a region whose
/// greatest estimate exceeds its `budget`.
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::a_preempted_lock_raises_to_the_ceiling_and_restores
pub fn task_unit_regions(input: &BodyInput<'_>) -> Result<(LirUnit, Vec<LockRegion>), MidFailure> {
    let BodyInput {
        unit,
        task,
        outputs,
        pwms,
        space: (space, space_bits),
        ..
    } = *input;
    let out_ix = output_index(task);
    if outputs.len() != out_ix.iter().flatten().count() {
        return Err(internal(format!(
            "task `{}`: {} output parameters and {} bound outputs",
            task.name,
            out_ix.iter().flatten().count(),
            outputs.len()
        )));
    }
    let addr_ty = match space_bits {
        16 => LirTy::I16,
        32 => LirTy::I32,
        b => return Err(unsupported(format!("a {b}-bit address space"))),
    };
    if let Some(o) = outputs.iter().find(|o| &o.space != space) {
        return Err(unsupported(format!(
            "pin of net `{}` in space `{}`, not the state space `{space}`",
            o.net, o.space
        )));
    }

    let states: Vec<Symbol> = task
        .states
        .iter()
        .map(|s| state_symbol(unit, &s.name))
        .collect();
    let mut data: Vec<LirData> = task
        .states
        .iter()
        .zip(&states)
        .map(|(s, sym)| state_item(s, sym, space))
        .collect();
    for a in &task.aggregates {
        data.push(aggregate_item(a, &state_symbol(unit, &a.name), space)?);
    }

    let entry = entry_symbol(unit);
    let body = body_symbol(unit);
    let mut spans = Vec::new();

    // @<unit>.entry: call the body, return.
    let generated = SpanPos::Generated(Symbol::new("entry"));
    let entry_fn = void_fn(
        &entry,
        vec![BlockB {
            instrs: vec![Instr {
                result: None,
                op: Op::Call {
                    callee: body.clone(),
                    args: Vec::new(),
                },
            }],
            spans: vec![generated.clone()],
            term: Some((Terminator::Ret(None), generated)),
        }],
        &mut spans,
    );

    // @<unit>.body: the statements in order.
    let env = Env {
        states: &states,
        tys: task.states.iter().map(|s| s.ty).collect(),
        outputs,
        pwms,
        sensors: input.sensors,
        fns: input.fns,
        counts: input.counts,
        latest_binds: input.latest_binds,
        consts: input.consts,
        unit,
        period_s: input.period_s,
        out_ix,
    };
    let mut b = FnBuilder::new(space, addr_ty, task.locals.len());
    b.new_block();
    b.stmts(&task.body, &env, task)?;
    b.end(Terminator::Ret(None), &source(&task.span));
    let body_fn = void_fn(&body, b.blocks, &mut spans);
    data.extend(b.blocks_data);

    let unit = LirUnit {
        name: unit.clone(),
        context: unit.clone(),
        spaces: vec![LirSpace {
            name: space.clone(),
            bits: space_bits,
            stack: false,
        }],
        data,
        fns: vec![entry_fn, body_fn],
        bounds: Vec::new(),
        ranges: Vec::new(),
        windows: Vec::new(),
        spans,
    };
    Ok((unit, b.regions))
}

/// The item of a state: a byte for a `bool`, a word for a number; `bss` when it starts at 0.
fn state_item(s: &State, sym: &Symbol, space: &Symbol) -> LirData {
    let n = state_bytes(s.ty);
    let bytes = s.init.to_le_bytes();
    LirData {
        sym: sym.clone(),
        space: space.clone(),
        kind: if s.init == 0 {
            DataKind::Bss
        } else {
            DataKind::Data
        },
        place: Place::Default,
        vectors: false,
        align: n,
        init: if s.init == 0 {
            vec![Init::Zero(n)]
        } else {
            vec![Init::Bytes(
                bytes[..usize::try_from(n).unwrap_or(1)].to_vec(),
            )]
        },
    }
}

/// The item of an aggregate `state` (ticket ~5Q7MAVE, lithos 4.12): a `PidState<U>` is two words,
/// `i` (the integrator, a mantissa of `U`) then `e_d_prev` (the error mantissa), `bss` because the
/// lifecycle `init` is `.zero`. Any other aggregate has no layout in this toolchain.
fn aggregate_item(
    a: &quartzite_front::AggState,
    sym: &Symbol,
    space: &Symbol,
) -> Result<LirData, MidFailure> {
    if !is_pid_state(&a.ty) {
        return Err(unsupported(format!(
            "the aggregate `state {}: {:?}`: only `PidState<U>` over a number quantity has a layout \
             (lithos 4.12)",
            a.name, a.ty
        )));
    }
    Ok(LirData {
        sym: sym.clone(),
        space: space.clone(),
        kind: DataKind::Bss,
        place: Place::Default,
        vectors: false,
        align: 4,
        init: vec![Init::Zero(8)],
    })
}

/// `PidState<U>` over a number quantity.
fn is_pid_state(ty: &quartzite_front::DeclTy) -> bool {
    use quartzite_front::DeclTy;
    matches!(
        ty,
        DeclTy::Named { name, args }
            if name.as_str() == "PidState"
                && matches!(args.as_slice(), [DeclTy::Quantity { repr: Ty::Num(_), .. }])
    )
}

/// A function `() -> void` of `blocks`, entry first, with one `span` row per line (the terminator
/// last) pushed to `rows`.
fn void_fn(sym: &Symbol, blocks: Vec<BlockB>, rows: &mut Vec<SpanRow>) -> LirFn {
    let mut out = Vec::new();
    for (id, b) in blocks.into_iter().enumerate() {
        let id = u32::try_from(id).unwrap_or(u32::MAX);
        let (term, at) = b.term.unwrap_or((
            Terminator::Ret(None),
            SpanPos::Generated(Symbol::new("end")),
        ));
        for (i, pos) in b.spans.into_iter().chain([at]).enumerate() {
            rows.push(SpanRow {
                func: sym.clone(),
                at: BlockLine {
                    block: id,
                    line: u32::try_from(i).unwrap_or(u32::MAX),
                },
                pos,
            });
        }
        out.push(Block {
            id,
            params: Vec::new(),
            instrs: b.instrs,
            term,
        });
    }
    LirFn {
        sym: sym.clone(),
        params: Vec::new(),
        result: None,
        noreturn: false,
        place: None,
        slots: Vec::new(),
        blocks: out,
    }
}
