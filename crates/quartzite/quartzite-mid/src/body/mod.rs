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
    Access, Expr, FactDb, PeripheralFact, PinFact, RegisterFact, SeqStep, SeqValue, SequenceFact,
    Stmt, Task,
};
use quartzite_lir::{
    Block, DataKind, IcmpPred, Init, Instr, LirData, LirFn, LirSpace, LirTy, LirUnit, MemClass, Op,
    Param, Place, ShiftBitOp, SpanPos, SpanRow, Terminator, Value,
};
use quartzite_lir::{BlockLine, Symbol};
use regolith_diag::Span;

use crate::types::{MidDefect, MidFailure};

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

/// The input of one program context's unit.
#[derive(Debug, Clone, Copy)]
pub struct BodyInput<'a> {
    /// The unit name and context id, `ctx.<name>` (29.5.5), suffix included.
    pub unit: &'a Symbol,
    /// The task.
    pub task: &'a Task,
    /// One entry per parameter of the task, in parameter order: the `run` line's argument bound.
    pub outputs: &'a [OutputOps],
    /// The space of the `state` items (the `frames` region's) and its `bits`.
    pub space: (&'a Symbol, u8),
}

fn unsupported(what: impl Into<String>) -> MidFailure {
    MidFailure::Defect(MidDefect::Unsupported(what.into()))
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

/// One function under construction: its block `b0`, the next value and the span of each line.
struct FnBuilder<'a> {
    space: &'a Symbol,
    addr_ty: LirTy,
    instrs: Vec<Instr>,
    spans: Vec<SpanPos>,
    next: u32,
}

impl FnBuilder<'_> {
    fn def(&mut self, ty: LirTy, op: Op, at: &SpanPos) -> Value {
        let v = Value(self.next);
        self.next += 1;
        self.instrs.push(Instr {
            result: Some(Param { value: v, ty }),
            op,
        });
        self.spans.push(at.clone());
        v
    }

    fn effect(&mut self, op: Op, at: &SpanPos) {
        self.instrs.push(Instr { result: None, op });
        self.spans.push(at.clone());
    }

    fn iconst(&mut self, ty: LirTy, n: u64, at: &SpanPos) -> Value {
        self.def(ty, Op::Iconst(i128::from(n)), at)
    }

    /// `e` as an `i8` holding 0 or 1.
    fn expr(&mut self, e: &Expr, states: &[Symbol], at: &SpanPos) -> Result<Value, MidFailure> {
        Ok(match e {
            Expr::Bool(b) => self.iconst(LirTy::I8, u64::from(*b), at),
            Expr::State(i) => {
                let sym = state_at(states, *i)?;
                let a = self.def(self.addr_ty, Op::Addr { sym, offset: 0 }, at);
                self.def(LirTy::I8, self.load(a), at)
            }
            Expr::Not(inner) => {
                let v = self.expr(inner, states, at)?;
                let one = self.iconst(LirTy::I8, 1, at);
                self.def(
                    LirTy::I8,
                    Op::Bits {
                        op: ShiftBitOp::Xor,
                        a: v,
                        b: one,
                    },
                    at,
                )
            }
        })
    }

    /// `<state> = e;`: one `plain` store of `i8`.
    fn assign(
        &mut self,
        state: u32,
        e: &Expr,
        states: &[Symbol],
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let v = self.expr(e, states, at)?;
        let sym = state_at(states, state)?;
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
        states: &[Symbol],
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
        let v = self.expr(e, states, at)?;
        let zero = self.iconst(LirTy::I8, 0, at);
        let c = self.def(
            LirTy::I1,
            Op::Icmp {
                pred: IcmpPred::Ne,
                a: v,
                b: zero,
            },
            at,
        );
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

    fn load(&self, addr: Value) -> Op {
        Op::Load {
            space: self.space.clone(),
            class: MemClass::Plain,
            addr,
        }
    }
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

/// The unit `ctx.<name>` of one program context (29.5.5): the `state` items, `@<unit>.entry` and
/// `@<unit>.body`, and a `span` row for every instruction.
///
/// # Errors
/// `MidDefect::Unsupported` naming a construct outside the subset (a pin in a second address space, a
/// space or register width `LIR@1` has no type for); `MidDefect::Internal` when the input breaks an
/// invariant of the front end (an index out of range, an output per parameter missing).
// frob:tests crates/quartzite/quartzite-mid/tests/body.rs::every_body_instruction_has_a_source_span
pub fn task_unit(input: &BodyInput<'_>) -> Result<LirUnit, MidFailure> {
    let BodyInput {
        unit,
        task,
        outputs,
        space: (space, space_bits),
    } = *input;
    if outputs.len() != task.params.len() {
        return Err(internal(format!(
            "task `{}`: {} parameters and {} bound outputs",
            task.name,
            task.params.len(),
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
    let data = task
        .states
        .iter()
        .zip(&states)
        .map(|(s, sym)| state_item(s.init, sym, space))
        .collect();

    let entry = entry_symbol(unit);
    let body = body_symbol(unit);
    let mut spans = Vec::new();

    // @<unit>.entry: call the body, return.
    let generated = SpanPos::Generated(Symbol::new("entry"));
    let entry_fn = void_fn(
        &entry,
        vec![Instr {
            result: None,
            op: Op::Call {
                callee: body.clone(),
                args: Vec::new(),
            },
        }],
    );
    push_spans(&mut spans, &entry, &[generated.clone(), generated]);

    // @<unit>.body: the statements in order.
    let mut b = FnBuilder {
        space,
        addr_ty,
        instrs: Vec::new(),
        spans: Vec::new(),
        next: 0,
    };
    for stmt in &task.body {
        match stmt {
            Stmt::Assign { state, value, span } => {
                b.assign(*state, value, &states, &source(span))?;
            }
            Stmt::PinSet { param, value, span } => {
                let o = usize::try_from(*param)
                    .ok()
                    .and_then(|i| outputs.get(i))
                    .ok_or_else(|| {
                        internal(format!("task `{}`: parameter {param} unbound", task.name))
                    })?;
                b.pin_set(o, value, &states, &source(span))?;
            }
            Stmt::BoardPath { path, .. } => {
                return Err(internal(format!(
                    "task `{}`: `{path}` reached stage 4 (stage 3 raises Q34018)",
                    task.name
                )));
            }
        }
    }
    let mut body_spans = b.spans;
    body_spans.push(source(&task.span));
    push_spans(&mut spans, &body, &body_spans);
    let body_fn = void_fn(&body, b.instrs);

    Ok(LirUnit {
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
    })
}

/// The item of a `bool` state: one byte, `bss` when it starts `false`.
fn state_item(init: bool, sym: &Symbol, space: &Symbol) -> LirData {
    LirData {
        sym: sym.clone(),
        space: space.clone(),
        kind: if init { DataKind::Data } else { DataKind::Bss },
        place: Place::Default,
        vectors: false,
        align: 1,
        init: if init {
            vec![Init::Bytes(vec![1])]
        } else {
            vec![Init::Zero(1)]
        },
    }
}

/// A function `() -> void` of one block `b0` ending `ret`.
fn void_fn(sym: &Symbol, instrs: Vec<Instr>) -> LirFn {
    LirFn {
        sym: sym.clone(),
        params: Vec::new(),
        result: None,
        noreturn: false,
        place: None,
        slots: Vec::new(),
        blocks: vec![Block {
            id: 0,
            params: Vec::new(),
            instrs,
            term: Terminator::Ret(None),
        }],
    }
}

/// One `span` row per line of block 0 of `func`, the terminator last.
fn push_spans(rows: &mut Vec<SpanRow>, func: &Symbol, lines: &[SpanPos]) {
    for (i, pos) in lines.iter().enumerate() {
        rows.push(SpanRow {
            func: func.clone(),
            at: BlockLine {
                block: 0,
                line: u32::try_from(i).unwrap_or(u32::MAX),
            },
            pos: pos.clone(),
        });
    }
}
