//! Register writes, reads and waits of the generated units: a `FieldRef` or a block `sequence` with
//! its arguments bound, resolved to addresses and masks (16.1b, 17.1, 18), then emitted as `LIR@1`.
//!
//! A write of a field is chosen by its access word (17.1): `rw` is a read-modify-write (one
//! `volatile` load, one `mmio1` store); `wo`, `w1s` and `w1c` store the field's bits alone; `w0c`
//! stores ones everywhere but where the value has a zero. Every other field of the register gets its
//! neutral write: a flag beside the field is never written back as read (an `rw` field beside flags
//! is read, the flags go out neutral), and a register with a `wo` field is not read. A write of a
//! whole register is one store. An `await c == v within d` is a load in a loop with the bound
//! `ceil(d * f)`, `f` the upper end of the core clock, and a trap at a generated site when the bound
//! is reached (29.5.5, decision N14-Q250).
//!
//! A sequence value that reads the register it writes (`p.MODER = (p.MODER & ~m) | v`, IC-QZ bump
//! ~QN4FGE8) is the same read-modify-write: it folds to `(old & keep) | value` with constant `keep`
//! and `value`, so a register read anywhere else, or a read that no constant mask folds, is
//! `MidDefect::Unsupported`. A field passed as an argument (`enable(r, field)`) is written as a
//! field a fact names.

use quartzite_front::{Access, FieldRef, RegisterFact, SeqTarget, SeqValue};
use quartzite_lir::{
    ArithOp, BoundKind, IcmpPred, IntMode, LirTy, MemClass, Op, ShiftBitOp, Symbol, Terminator,
    Value,
};

use super::lir::Func;
use super::{Ratio, RtFacts, RtStep, internal, unsupported};
use crate::types::MidFailure;

/// An argument of a sequence: a peripheral, an integer or a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Arg {
    Periph(Symbol),
    Int(u64),
    Field(FieldRef),
}

/// A folded sequence value: a constant, or `(old & keep) | or` of the register the step writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Val {
    Const(u64),
    Rmw { keep: u64, or: u64 },
}

/// One resolved register operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Mmio {
    /// A store; with `keep`, first a load whose bits under `keep` are kept.
    Write {
        space: Symbol,
        addr: u64,
        ty: LirTy,
        keep: Option<u64>,
        value: u64,
    },
    /// A store of the address of a symbol.
    WriteAddr {
        space: Symbol,
        addr: u64,
        ty: LirTy,
        sym: Symbol,
    },
    /// A load whose value is not kept.
    Read { space: Symbol, addr: u64, ty: LirTy },
    /// A load in a loop until `(v >> shift) & mask == equals`, at most `bound` turns.
    Await {
        space: Symbol,
        addr: u64,
        ty: LirTy,
        shift: u8,
        mask: u64,
        equals: u64,
        bound: u64,
    },
    /// A counted loop of `turns` turns: the `settle` of a sequence (decision N14-Q253).
    Settle { turns: u64 },
}

fn ty_of(bits: u8) -> Result<LirTy, MidFailure> {
    match bits {
        8 => Ok(LirTy::I8),
        16 => Ok(LirTy::I16),
        32 => Ok(LirTy::I32),
        b => Err(unsupported(format!("register of {b} bits"))),
    }
}

fn ones(bits: u8) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

/// A register of a peripheral, with its address and the field named, when one is.
struct Reg<'a> {
    space: Symbol,
    addr: u64,
    fact: &'a RegisterFact,
    /// `(lo, bits, access)` of the field.
    field: Option<(u8, u8, Access)>,
}

fn reg<'a>(
    facts: &'a dyn RtFacts,
    periph: &Symbol,
    reg: &Symbol,
    field: Option<&Symbol>,
) -> Result<Reg<'a>, MidFailure> {
    let p = facts
        .peripheral(periph)
        .ok_or_else(|| internal(format!("no peripheral row `{periph}`")))?;
    let r = facts.register(&p.block, reg).ok_or_else(|| {
        internal(format!(
            "block `{}` of `{periph}` has no register `{reg}`",
            p.block
        ))
    })?;
    let field = match field {
        None => None,
        Some(name) => {
            let f = r.fields.iter().find(|f| &f.name == name).ok_or_else(|| {
                internal(format!(
                    "register `{}.{reg}` has no field `{name}`",
                    p.block
                ))
            })?;
            Some((f.lo, f.bits, f.access))
        }
    };
    Ok(Reg {
        space: p.space.clone(),
        addr: p.base + r.offset,
        fact: r,
        field,
    })
}

/// The `(keep, value)` of a store to one field: every other field gets its neutral write (17.1) --
/// `rw` is read back and kept, `w1c`/`w1s`/`wo`/`ro` are written 0, `w0c` is written 1 -- so a
/// flag beside the field is neither cleared nor set. A register with a `wo` field is never read:
/// an `rw` field beside it has no value to keep (`unsupported`).
fn field_store(
    r: &Reg<'_>,
    (lo, bits, access): (u8, u8, Access),
    value: u64,
    what: &str,
) -> Result<(Option<u64>, u64), MidFailure> {
    let full = ones(r.fact.bits);
    let mask = ones(bits) << lo;
    let v = (value << lo) & mask;
    let (mut rw, mut ro, mut w0c, mut listed) = (0u64, 0u64, 0u64, mask);
    let mut has_wo = access == Access::Wo;
    for g in r
        .fact
        .fields
        .iter()
        .filter(|g| (ones(g.bits) << g.lo) & mask == 0)
    {
        let gm = ones(g.bits) << g.lo;
        listed |= gm;
        has_wo |= g.access == Access::Wo;
        match g.access {
            Access::Rw => rw |= gm,
            Access::W0c => w0c |= gm,
            Access::Ro => ro |= gm,
            Access::Wo | Access::W1c | Access::W1s => {}
        }
    }
    if access == Access::Ro {
        return Err(unsupported(format!("write of the read-only field {what}")));
    }
    let reads = access == Access::Rw || rw != 0;
    if reads && has_wo {
        return Err(unsupported(format!(
            "write of {what}: an `rw` field beside a `wo` field cannot be kept, the register is not read"
        )));
    }
    if reads {
        // Read back what an `rw` field, a `ro` field and a reserved bit hold; every flag beside is written neutral.
        return Ok((Some(rw | ro | (full & !listed)), v | w0c));
    }
    let open = if access == Access::W0c {
        full & !listed
    } else {
        0
    };
    Ok((None, v | w0c | open))
}

fn write(r: &Reg<'_>, value: u64, what: &str) -> Result<Mmio, MidFailure> {
    let ty = ty_of(r.fact.bits)?;
    let full = ones(r.fact.bits);
    let (keep, value) = match r.field {
        None => {
            if r.fact.access == Some(Access::Ro) {
                return Err(unsupported(format!(
                    "write of the read-only register {what}"
                )));
            }
            if value > full {
                return Err(unsupported(format!("value {value:#x} wider than {what}")));
            }
            (None, value)
        }
        Some((lo, bits, access)) => {
            if value > ones(bits) {
                return Err(unsupported(format!("value {value:#x} wider than {what}")));
            }
            field_store(r, (lo, bits, access), value, what)?
        }
    };
    Ok(Mmio::Write {
        space: r.space.clone(),
        addr: r.addr,
        ty,
        keep,
        value,
    })
}

/// The write of `value` to a field (or a whole register) a fact names.
pub(crate) fn field_write(
    facts: &dyn RtFacts,
    f: &FieldRef,
    value: u64,
) -> Result<Mmio, MidFailure> {
    let r = reg(facts, &f.peripheral, &f.reg, f.field.as_ref())?;
    write(&r, value, &field_text(f))
}

/// The store of a symbol's address to a whole register (the `vector_base` write of S2).
pub(crate) fn field_write_addr(
    facts: &dyn RtFacts,
    f: &FieldRef,
    sym: Symbol,
) -> Result<Mmio, MidFailure> {
    let r = reg(facts, &f.peripheral, &f.reg, f.field.as_ref())?;
    if r.field.is_some() {
        return Err(unsupported(format!(
            "an address stored in the field {}",
            field_text(f)
        )));
    }
    Ok(Mmio::WriteAddr {
        space: r.space,
        addr: r.addr,
        ty: ty_of(r.fact.bits)?,
        sym,
    })
}

/// Where a value is loaded from: the space, address, register type, and the field's shift and mask.
pub(crate) struct Load {
    pub(crate) space: Symbol,
    pub(crate) addr: u64,
    pub(crate) ty: LirTy,
    shift: u8,
    mask: u64,
}

/// The load of `periph.reg` bits `lo .. lo + bits`, or of a named field of it.
pub(crate) fn load_of(
    facts: &dyn RtFacts,
    (periph, name): (&Symbol, &Symbol),
    at: LoadAt<'_>,
) -> Result<Load, MidFailure> {
    let field = match at {
        LoadAt::Field(f) => Some(f),
        LoadAt::Bits(_) => None,
    };
    let r = reg(facts, periph, name, field)?;
    let (shift, mask) = match (at, r.field) {
        (LoadAt::Bits(m), _) => (0, m),
        (LoadAt::Field(_), Some((lo, bits, _))) => (lo, ones(bits)),
        (LoadAt::Field(_), None) => return Err(internal("a field load without its field")),
    };
    Ok(Load {
        space: r.space,
        addr: r.addr,
        ty: ty_of(r.fact.bits)?,
        shift,
        mask,
    })
}

/// Which bits of a register a [`Load`] keeps.
#[derive(Clone, Copy)]
pub(crate) enum LoadAt<'a> {
    Bits(u64),
    Field(&'a Symbol),
}

/// Emit the load and keep its bits under the mask, shifted down to bit 0; the value is of the
/// register's type.
pub(crate) fn emit_load(f: &mut Func, load: &Load) -> Value {
    let addr = f.konst(LirTy::I32, load.addr);
    let mut word = f.def(
        load.ty,
        Op::Load {
            space: load.space.clone(),
            class: MemClass::Volatile,
            addr,
        },
    );
    if load.shift > 0 {
        let by = f.konst(load.ty, u64::from(load.shift));
        word = f.def(
            load.ty,
            Op::Bits {
                op: ShiftBitOp::Lshr,
                a: word,
                b: by,
            },
        );
    }
    let mask = f.konst(load.ty, load.mask);
    f.def(
        load.ty,
        Op::Bits {
            op: ShiftBitOp::And,
            a: word,
            b: mask,
        },
    )
}

/// One load of the register a fact names.
pub(crate) fn field_read(facts: &dyn RtFacts, f: &FieldRef) -> Result<Mmio, MidFailure> {
    let r = reg(facts, &f.peripheral, &f.reg, None)?;
    Ok(Mmio::Read {
        space: r.space,
        addr: r.addr,
        ty: ty_of(r.fact.bits)?,
    })
}

fn field_text(f: &FieldRef) -> String {
    match &f.field {
        Some(x) => format!("{}.{}.{x}", f.peripheral, f.reg),
        None => format!("{}.{}", f.peripheral, f.reg),
    }
}

/// A constant sequence value.
fn value(v: &SeqValue, args: &[Arg]) -> Result<u64, MidFailure> {
    match fold(v, args, None)? {
        Val::Const(n) => Ok(n),
        Val::Rmw { .. } => Err(unsupported("a register read outside a read-modify-write")),
    }
}

/// Fold a sequence value; `own` is the whole register the step writes, the one register it may read.
#[allow(clippy::many_single_char_names)] // operands of the 16.1b value grammar: a, b, x, y, c
fn fold(v: &SeqValue, args: &[Arg], own: Option<&SeqTarget>) -> Result<Val, MidFailure> {
    let konst = |x: &SeqValue| match fold(x, args, own)? {
        Val::Const(n) => Ok(n),
        Val::Rmw { .. } => Err(unsupported("a register read under `<<`, `+` or `*`")),
    };
    Ok(match v {
        SeqValue::Int(n) => Val::Const(*n),
        SeqValue::Bool(b) => Val::Const(u64::from(*b)),
        SeqValue::Param(i) => match args.get(*i as usize) {
            Some(Arg::Int(n)) => Val::Const(*n),
            Some(Arg::Periph(p)) => {
                return Err(unsupported(format!("peripheral `{p}` used as a value")));
            }
            Some(Arg::Field(f)) => {
                return Err(unsupported(format!(
                    "field `{}` used as a value",
                    field_text(f)
                )));
            }
            None => return Err(internal(format!("sequence parameter {i} not bound"))),
        },
        SeqValue::Shl(a, b) => {
            let (a, b) = (konst(a)?, konst(b)?);
            Val::Const(
                u32::try_from(b)
                    .ok()
                    .and_then(|b| a.checked_shl(b))
                    .ok_or_else(|| unsupported("shift out of a 64-bit value in a sequence"))?,
            )
        }
        SeqValue::Add(a, b) => Val::Const(
            konst(a)?
                .checked_add(konst(b)?)
                .ok_or_else(|| unsupported("overflow in a sequence value"))?,
        ),
        SeqValue::Mul(a, b) => Val::Const(
            konst(a)?
                .checked_mul(konst(b)?)
                .ok_or_else(|| unsupported("overflow in a sequence value"))?,
        ),
        SeqValue::Not(a) => Val::Const(!konst(a)?),
        SeqValue::And(a, b) => match (fold(a, args, own)?, fold(b, args, own)?) {
            (Val::Const(x), Val::Const(y)) => Val::Const(x & y),
            (Val::Rmw { keep, or }, Val::Const(c)) | (Val::Const(c), Val::Rmw { keep, or }) => {
                Val::Rmw {
                    keep: keep & c,
                    or: or & c,
                }
            }
            _ => return Err(unsupported("`&` of two register reads")),
        },
        SeqValue::Or(a, b) => match (fold(a, args, own)?, fold(b, args, own)?) {
            (Val::Const(x), Val::Const(y)) => Val::Const(x | y),
            (Val::Rmw { keep, or }, Val::Const(c)) | (Val::Const(c), Val::Rmw { keep, or }) => {
                Val::Rmw { keep, or: or | c }
            }
            _ => return Err(unsupported("`|` of two register reads")),
        },
        SeqValue::Read(t) => match own {
            Some(o) if o.param == t.param && o.reg == t.reg && t.field.is_none() => Val::Rmw {
                keep: u64::MAX,
                or: 0,
            },
            _ => {
                return Err(unsupported(format!(
                    "a read of `{}` other than the whole register the step writes",
                    t.reg
                )));
            }
        },
    })
}

fn target<'a>(facts: &'a dyn RtFacts, t: &SeqTarget, args: &[Arg]) -> Result<Reg<'a>, MidFailure> {
    match args.get(t.param as usize) {
        Some(Arg::Periph(p)) => reg(facts, p, &t.reg, t.field.as_ref()),
        Some(Arg::Int(_) | Arg::Field(_)) => Err(unsupported(format!(
            "sequence target `{}` through a parameter that is not a peripheral",
            t.reg
        ))),
        None => Err(internal(format!(
            "sequence parameter {} not bound",
            t.param
        ))),
    }
}

/// The operations of `sequence <name>` of the block of `args[0]`, its steps in the order written.
/// `clock_hi` is the upper end of the core clock an `await` is bounded by.
#[allow(clippy::many_single_char_names)] // `p`, `r`, `t`, `v`, `f`: peripheral, register, target, value, field
pub(crate) fn sequence(
    facts: &dyn RtFacts,
    name: &str,
    args: &[Arg],
    clock_hi: Option<Ratio>,
) -> Result<Vec<Mmio>, MidFailure> {
    let Some(Arg::Periph(p)) = args.first() else {
        return Err(internal(format!(
            "sequence `{name}` without its peripheral"
        )));
    };
    let block = facts
        .peripheral(p)
        .ok_or_else(|| internal(format!("no peripheral row `{p}`")))?
        .block
        .clone();
    let seq = facts
        .sequence(&block, &Symbol::new(name))
        .ok_or_else(|| unsupported(format!("block `{block}` without a `{name}` sequence")))?;
    if seq.params.len() != args.len() {
        return Err(internal(format!(
            "sequence `{block}.{name}` takes {} arguments, given {}",
            seq.params.len(),
            args.len()
        )));
    }
    let mut out = Vec::new();
    for step in &seq.steps {
        match step {
            RtStep::Write {
                target: t,
                value: v,
            } => {
                let r = target(facts, t, args)?;
                let what = format!("{block}.{name}");
                let own = t.field.is_none().then_some(t);
                match fold(v, args, own)? {
                    Val::Const(n) => out.push(write(&r, n, &what)?),
                    Val::Rmw { keep, or } => {
                        if r.fact.access != Some(Access::Rw) {
                            return Err(unsupported(format!(
                                "read-modify-write of `{}` in {what}, not an `rw` register",
                                t.reg
                            )));
                        }
                        let full = ones(r.fact.bits);
                        out.push(Mmio::Write {
                            space: r.space,
                            addr: r.addr,
                            ty: ty_of(r.fact.bits)?,
                            keep: Some(keep & full),
                            value: or & full,
                        });
                    }
                }
            }
            RtStep::WriteParam { param, value: v } => match args.get(*param as usize) {
                Some(Arg::Field(f)) => out.push(field_write(facts, f, value(v, args)?)?),
                Some(_) => {
                    return Err(unsupported(format!(
                        "`{block}.{name}` writes parameter {param}, which is not a field"
                    )));
                }
                None => return Err(internal(format!("sequence parameter {param} not bound"))),
            },
            RtStep::Await {
                target: t,
                equals,
                within_s,
            } => {
                let r = target(facts, t, args)?;
                let f = clock_hi.ok_or_else(|| {
                    unsupported(format!(
                        "await of `{block}.{name}` with no core clock stated"
                    ))
                })?;
                let bound = within_s
                    .times(f)
                    .map(Ratio::ceil)
                    .and_then(|n| u64::try_from(n).ok())
                    .filter(|&n| n <= u64::from(u32::MAX >> 1))
                    .ok_or_else(|| unsupported(format!("await bound of `{block}.{name}`")))?;
                let (shift, mask) = match r.field {
                    Some((lo, bits, _)) => (lo, ones(bits)),
                    None => (0, ones(r.fact.bits)),
                };
                out.push(Mmio::Await {
                    space: r.space,
                    addr: r.addr,
                    ty: ty_of(r.fact.bits)?,
                    shift,
                    mask,
                    equals: value(equals, args)?,
                    bound,
                });
            }
        }
    }
    if let Some(n) = seq.settle {
        if n > u64::from(u32::MAX >> 1) {
            return Err(unsupported(format!("settle of `{block}.{name}`")));
        }
        out.push(Mmio::Settle { turns: n });
    }
    Ok(out)
}

/// The width in bits of what `sequence <name>` writes from its parameter `param`: the field or
/// register of its first such step.
pub(crate) fn param_bits(
    facts: &dyn RtFacts,
    name: &str,
    args: &[Arg],
    param: u32,
) -> Result<u8, MidFailure> {
    let Some(Arg::Periph(p)) = args.first() else {
        return Err(internal(format!(
            "sequence `{name}` without its peripheral"
        )));
    };
    let block = &facts
        .peripheral(p)
        .ok_or_else(|| internal(format!("no peripheral row `{p}`")))?
        .block;
    let seq = facts
        .sequence(block, &Symbol::new(name))
        .ok_or_else(|| unsupported(format!("block `{block}` without a `{name}` sequence")))?;
    for step in &seq.steps {
        if let RtStep::Write {
            target: t,
            value: SeqValue::Param(i),
        } = step
            && *i == param
        {
            let r = target(facts, t, args)?;
            return Ok(r.field.map_or(r.fact.bits, |(_, bits, _)| bits));
        }
    }
    Err(unsupported(format!(
        "sequence `{block}.{name}` writes no parameter {param}"
    )))
}

/// Emit `ops` into `f` at its current block; an `await` gets the next generated panic site.
pub(crate) fn emit(f: &mut Func, ops: &[Mmio], sites: &mut u32) {
    for op in ops {
        match op {
            Mmio::Write {
                space,
                addr,
                ty,
                keep,
                value,
            } => {
                let a = f.konst(LirTy::I32, *addr);
                let v = match keep {
                    None => f.konst(*ty, *value),
                    Some(k) => {
                        let old = f.def(
                            *ty,
                            Op::Load {
                                space: space.clone(),
                                class: MemClass::Volatile,
                                addr: a,
                            },
                        );
                        let km = f.konst(*ty, *k);
                        let kept = f.def(
                            *ty,
                            Op::Bits {
                                op: ShiftBitOp::And,
                                a: old,
                                b: km,
                            },
                        );
                        let nv = f.konst(*ty, *value);
                        f.def(
                            *ty,
                            Op::Bits {
                                op: ShiftBitOp::Or,
                                a: kept,
                                b: nv,
                            },
                        )
                    }
                };
                f.emit(Op::Store {
                    space: space.clone(),
                    class: MemClass::Mmio1,
                    addr: a,
                    value: v,
                });
            }
            Mmio::WriteAddr {
                space,
                addr,
                ty,
                sym,
            } => {
                let a = f.konst(LirTy::I32, *addr);
                let v = f.def(
                    *ty,
                    Op::Addr {
                        sym: sym.clone(),
                        offset: 0,
                    },
                );
                f.emit(Op::Store {
                    space: space.clone(),
                    class: MemClass::Mmio1,
                    addr: a,
                    value: v,
                });
            }
            Mmio::Read { space, addr, ty } => {
                let a = f.konst(LirTy::I32, *addr);
                f.def(
                    *ty,
                    Op::Load {
                        space: space.clone(),
                        class: MemClass::Volatile,
                        addr: a,
                    },
                );
            }
            Mmio::Await {
                space,
                addr,
                ty,
                shift,
                mask,
                equals,
                bound,
            } => {
                let site = *sites;
                *sites += 1;
                emit_await(f, space, *addr, *ty, (*shift, *mask, *equals), *bound, site);
            }
            Mmio::Settle { turns } => emit_settle(f, *turns),
        }
    }
}

/// `b_h(i)`: exit at `i == turns`, else `b_n`: `i + 1`, back to `b_h`; `bound turns`.
fn emit_settle(f: &mut Func, turns: u64) {
    let zero = f.konst(LirTy::I32, 0);
    let (h, hp) = f.block(&[LirTy::I32]);
    let (n, _) = f.block(&[]);
    let (x, _) = f.block(&[]);
    f.jump(h, vec![zero]);
    f.bound(h, BoundKind::Count(turns));
    f.switch(h);
    let lim = f.konst(LirTy::I32, turns);
    let at = f.def(
        LirTy::I1,
        Op::Icmp {
            pred: IcmpPred::Eq,
            a: hp[0],
            b: lim,
        },
    );
    f.br(at, x, n);
    f.switch(n);
    let one = f.konst(LirTy::I32, 1);
    let i2 = f.def(
        LirTy::I32,
        Op::Arith {
            op: ArithOp::Add,
            mode: IntMode::Wrap,
            a: hp[0],
            b: one,
            site: None,
        },
    );
    f.jump(h, vec![i2]);
    f.switch(x);
}

/// `b_h(i)`: load, test, exit; `b_c`: trap at the bound; `b_n`: `i + 1`, back to `b_h`.
#[allow(clippy::many_single_char_names)] // h, c, t, n, x: the blocks of one loop
fn emit_await(
    f: &mut Func,
    space: &Symbol,
    addr: u64,
    ty: LirTy,
    (shift, mask, equals): (u8, u64, u64),
    bound: u64,
    site: u32,
) {
    let zero = f.konst(LirTy::I32, 0);
    let (h, hp) = f.block(&[LirTy::I32]);
    let (c, _) = f.block(&[]);
    let (t, _) = f.block(&[]);
    let (n, _) = f.block(&[]);
    let (x, _) = f.block(&[]);
    f.jump(h, vec![zero]);
    f.bound(h, BoundKind::Count(bound));

    f.switch(h);
    let a = f.konst(LirTy::I32, addr);
    let mut v = f.def(
        ty,
        Op::Load {
            space: space.clone(),
            class: MemClass::Volatile,
            addr: a,
        },
    );
    if shift > 0 {
        let s = f.konst(ty, u64::from(shift));
        v = f.def(
            ty,
            Op::Bits {
                op: ShiftBitOp::Lshr,
                a: v,
                b: s,
            },
        );
    }
    let m = f.konst(ty, mask);
    let fv = f.def(
        ty,
        Op::Bits {
            op: ShiftBitOp::And,
            a: v,
            b: m,
        },
    );
    let e = f.konst(ty, equals);
    let ok = f.def(
        LirTy::I1,
        Op::Icmp {
            pred: IcmpPred::Eq,
            a: fv,
            b: e,
        },
    );
    f.br(ok, x, c);

    f.switch(c);
    let lim = f.konst(LirTy::I32, bound);
    let at = f.def(
        LirTy::I1,
        Op::Icmp {
            pred: IcmpPred::Eq,
            a: hp[0],
            b: lim,
        },
    );
    f.br(at, t, n);

    f.switch(t);
    f.term(Terminator::Trap(site));

    f.switch(n);
    let one = f.konst(LirTy::I32, 1);
    let i2 = f.def(
        LirTy::I32,
        Op::Arith {
            op: ArithOp::Add,
            mode: IntMode::Wrap,
            a: hp[0],
            b: one,
            site: None,
        },
    );
    f.jump(h, vec![i2]);

    f.switch(x);
}
