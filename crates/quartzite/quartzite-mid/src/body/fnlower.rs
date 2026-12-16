//! A typed `fn` body to `LIR@1` (lithos 14.5, N14-Q297, N14-L450): the exact program the front
//! exports (`FnSummary::ir`) becomes one function `@<unit>.<name>` taking the scalar parameters as
//! `i32` and one result block address (result `k` is stored there at `4 k` as an `i32`).
//!
//! A node is `i32` when its proved interval fits `i32`, else `i64`. Only the forms the two-word
//! rule allows are built: an `i64` node is a product of two `i32` nodes, a sum or difference of
//! `i64` nodes, or a negation; it is narrowed once by a rounded shift (a power of two divisor). A
//! node outside this form is refused by name and the `fn` stays a refusal.
//!
//! Operands are emitted on demand (post order), so a `mul` stands immediately before the `add` that
//! consumes it: the backend fuses that pair into `smlal`.

use quartzite_front::{FnIr, FnOp, FnRound};
use quartzite_lir::{
    ArithOp, IcmpPred, IntMode, LirFn, LirSpace, LirTy, LirUnit, MemClass, Op, Param, ShiftBitOp,
    SpanPos, SpanRow, Symbol, Terminator, UnaryOp, Value,
};

use super::model::QUARTER_TURN;
use super::{BlockB, FnBuilder, unsupported};
use crate::types::MidFailure;

/// What `fn_unit` lowers: the unit name, the symbol of the function, its program and the space.
pub struct FnInput<'a> {
    /// The unit, e.g. `fn.clarke_park`.
    pub unit: &'a Symbol,
    /// The context of the unit (the build's context, e.g. `main`).
    pub context: &'a Symbol,
    /// The function symbol, e.g. `fn.clarke_park.run`.
    pub sym: &'a Symbol,
    /// The program.
    pub ir: &'a FnIr,
    /// The address space of the result pointers and its width in bits (16 or 32).
    pub space: (&'a Symbol, u8),
    /// Where the lines point (the `fn` item).
    pub at: SpanPos,
}

const fn fits32(lo: i128, hi: i128) -> bool {
    lo >= -(1 << 31) && hi < (1 << 31)
}

struct Lower<'a> {
    b: FnBuilder<'a>,
    ir: &'a FnIr,
    params: Vec<Value>,
    memo: Vec<Option<(Value, LirTy)>>,
    at: SpanPos,
}

impl Lower<'_> {
    fn widen(&mut self, v: (Value, LirTy)) -> Value {
        if v.1 == LirTy::I64 {
            return v.0;
        }
        let at = self.at.clone();
        self.b.def(
            LirTy::I64,
            Op::Unary {
                op: UnaryOp::Sext,
                a: v.0,
                site: None,
            },
            &at,
        )
    }

    fn narrow(&mut self, v: Value) -> Value {
        let at = self.at.clone();
        self.b.def(
            LirTy::I32,
            Op::Unary {
                op: UnaryOp::Trunc,
                a: v,
                site: None,
            },
            &at,
        )
    }

    fn bin(&mut self, ty: LirTy, op: ArithOp, a: Value, b: Value) -> Value {
        let at = self.at.clone();
        self.b.def(
            ty,
            Op::Arith {
                op,
                mode: IntMode::Wrap,
                a,
                b,
                site: None,
            },
            &at,
        )
    }

    fn shift(&mut self, ty: LirTy, op: ShiftBitOp, a: Value, n: i128) -> Value {
        let at = self.at.clone();
        let c = self.b.def(ty, Op::Iconst(n), &at);
        self.b.def(ty, Op::Bits { op, a, b: c }, &at)
    }

    /// `pick(a < b) ? a : b` (`min`) or the larger (`max`), in the type of the operands.
    fn minmax(&mut self, ty: LirTy, a: Value, b: Value, max: bool) -> Value {
        let at = self.at.clone();
        let lt = self.b.icmp(IcmpPred::Slt, a, b, &at);
        let (x, y) = if max { (b, a) } else { (a, b) };
        self.b.def(
            ty,
            Op::Select {
                cond: lt,
                a: x,
                b: y,
            },
            &at,
        )
    }

    #[allow(clippy::many_single_char_names, clippy::too_many_lines)]
    fn node(&mut self, i: u32) -> Result<(Value, LirTy), MidFailure> {
        let ix = i as usize;
        if let Some(v) = self.memo.get(ix).copied().flatten() {
            return Ok(v);
        }
        let n = self
            .ir
            .nodes
            .get(ix)
            .ok_or_else(|| unsupported(format!("fn program: node {i} is missing")))?;
        let (lo, hi) = (n.lo, n.hi);
        let want = if fits32(lo, hi) {
            LirTy::I32
        } else {
            LirTy::I64
        };
        let at = self.at.clone();
        let out = match &n.op {
            FnOp::Const(c) => (self.b.def(want, Op::Iconst(*c), &at), want),
            FnOp::Param(p) => {
                let v = *self
                    .params
                    .get(*p as usize)
                    .ok_or_else(|| unsupported("fn program: a parameter is missing"))?;
                (v, LirTy::I32)
            }
            FnOp::Add(a, b) | FnOp::Sub(a, b) => {
                let op = if matches!(n.op, FnOp::Add(..)) {
                    ArithOp::Add
                } else {
                    ArithOp::Sub
                };
                let (x, y) = (self.node(*a)?, self.node(*b)?);
                self.addsub(op, x, y, want)
            }
            FnOp::Neg(a) => {
                let x = self.node(*a)?;
                let ty = if want == LirTy::I64 || x.1 == LirTy::I64 {
                    LirTy::I64
                } else {
                    LirTy::I32
                };
                let xv = if ty == LirTy::I64 { self.widen(x) } else { x.0 };
                let z = self.b.def(ty, Op::Iconst(0), &at);
                let r = self.bin(ty, ArithOp::Sub, z, xv);
                self.settle(r, ty, want)
            }
            FnOp::Mul(a, b) => {
                let (x, y) = (self.node(*a)?, self.node(*b)?);
                if x.1 == LirTy::I64 || y.1 == LirTy::I64 {
                    return Err(unsupported(
                        "fn: a product of a two-word operand (a product takes one-word operands)",
                    ));
                }
                if want == LirTy::I32 {
                    (self.bin(LirTy::I32, ArithOp::Mul, x.0, y.0), LirTy::I32)
                } else {
                    let (xw, yw) = (self.widen(x), self.widen(y));
                    (self.bin(LirTy::I64, ArithOp::Mul, xw, yw), LirTy::I64)
                }
            }
            FnOp::RoundDiv { x, by, mode } => {
                let v = self.node(*x)?;
                self.round_div(v, *by, *mode, want)?
            }
            FnOp::Sat { x, lo: l, hi: h } => {
                let v = self.node(*x)?;
                let c1 = self.b.def(v.1, Op::Iconst(*l), &at);
                let c2 = self.b.def(v.1, Op::Iconst(*h), &at);
                let low = self.minmax(v.1, v.0, c1, true);
                (self.minmax(v.1, low, c2, false), v.1)
            }
            FnOp::Max(a, b) | FnOp::Min(a, b) => {
                let max = matches!(n.op, FnOp::Max(..));
                let (x, y) = (self.node(*a)?, self.node(*b)?);
                let ty = if x.1 == LirTy::I64 || y.1 == LirTy::I64 {
                    LirTy::I64
                } else {
                    LirTy::I32
                };
                let (xv, yv) = if ty == LirTy::I64 {
                    (self.widen(x), self.widen(y))
                } else {
                    (x.0, y.0)
                };
                (self.minmax(ty, xv, yv, max), ty)
            }
            FnOp::Sin(a) | FnOp::Cos(a) => {
                let cos = matches!(n.op, FnOp::Cos(..));
                let t = self.node(*a)?;
                if t.1 != LirTy::I32 {
                    return Err(unsupported("fn: an angle of two words"));
                }
                let t = if cos {
                    let q = self.b.word(QUARTER_TURN, &at);
                    let s = self.b.arith(ArithOp::Add, t.0, q, &at);
                    let m = self.b.word(0xFFFF, &at);
                    self.b.bitv(ShiftBitOp::And, s, m, &at)
                } else {
                    let m = self.b.word(0xFFFF, &at);
                    self.b.bitv(ShiftBitOp::And, t.0, m, &at)
                };
                (self.b.sin_q15(t, &at), LirTy::I32)
            }
        };
        if let Some(slot) = self.memo.get_mut(ix) {
            *slot = Some(out);
        }
        Ok(out)
    }

    /// `x +/- y` in the node's type: `i64` when the node or an operand is two words.
    fn addsub(
        &mut self,
        op: ArithOp,
        x: (Value, LirTy),
        y: (Value, LirTy),
        want: LirTy,
    ) -> (Value, LirTy) {
        let ty = if want == LirTy::I64 || x.1 == LirTy::I64 || y.1 == LirTy::I64 {
            LirTy::I64
        } else {
            LirTy::I32
        };
        if ty == LirTy::I32 {
            return (self.bin(ty, op, x.0, y.0), ty);
        }
        let (xw, yw) = (self.widen(x), self.widen(y));
        let r = self.bin(ty, op, xw, yw);
        self.settle(r, ty, want)
    }

    /// A value computed in `have`, presented in the type `want` the interval allows.
    fn settle(&mut self, v: Value, have: LirTy, want: LirTy) -> (Value, LirTy) {
        if have == LirTy::I64 && want == LirTy::I32 {
            (self.narrow(v), LirTy::I32)
        } else {
            (v, have)
        }
    }

    fn round_div(
        &mut self,
        v: (Value, LirTy),
        by: i128,
        mode: FnRound,
        want: LirTy,
    ) -> Result<(Value, LirTy), MidFailure> {
        if want != LirTy::I32 {
            return Err(unsupported(
                "fn: a quotient of two words (a two-word value is narrowed once)",
            ));
        }
        let at = self.at.clone();
        if by == 1 {
            return Ok(self.settle(v.0, v.1, want));
        }
        if by > 0 && by & (by - 1) == 0 {
            let k = i128::from(by.trailing_zeros());
            let ty = v.1;
            let bits = if ty == LirTy::I64 { 63 } else { 31 };
            let adj = match mode {
                FnRound::Floor => None,
                FnRound::Ceil => Some(self.b.def(ty, Op::Iconst(by - 1), &at)),
                FnRound::Trunc => {
                    let m = self.shift(ty, ShiftBitOp::Ashr, v.0, bits);
                    let c = self.b.def(ty, Op::Iconst(by - 1), &at);
                    Some(self.b.def(
                        ty,
                        Op::Bits {
                            op: ShiftBitOp::And,
                            a: m,
                            b: c,
                        },
                        &at,
                    ))
                }
                FnRound::Round => {
                    // x + 2^(k-1) - (x < 0): half away from zero
                    let m = self.shift(ty, ShiftBitOp::Ashr, v.0, bits);
                    let h = self.b.def(ty, Op::Iconst(by / 2), &at);
                    Some(self.bin(ty, ArithOp::Add, m, h))
                }
                FnRound::RoundEven => {
                    // x + 2^(k-1) - 1 + bit k of x: a tie goes to the even neighbour
                    let bit = self.shift(ty, ShiftBitOp::Ashr, v.0, k);
                    let one = self.b.def(ty, Op::Iconst(1), &at);
                    let odd = self.b.def(
                        ty,
                        Op::Bits {
                            op: ShiftBitOp::And,
                            a: bit,
                            b: one,
                        },
                        &at,
                    );
                    let h = self.b.def(ty, Op::Iconst(by / 2 - 1), &at);
                    Some(self.bin(ty, ArithOp::Add, h, odd))
                }
            };
            let s = match adj {
                Some(a) => self.bin(ty, ArithOp::Add, v.0, a),
                None => v.0,
            };
            let r = self.shift(ty, ShiftBitOp::Ashr, s, k);
            return Ok(self.settle(r, ty, want));
        }
        if v.1 == LirTy::I64 {
            return Err(unsupported(
                "fn: a two-word value divided by a divisor that is not a power of two",
            ));
        }
        let b = self.b.word(i64::try_from(by).unwrap_or(i64::MAX), &at);
        let r = match mode {
            FnRound::Floor => self
                .b
                .divide(quartzite_front::DivMode::Floor, v.0, b, 0, &at),
            FnRound::Ceil => self
                .b
                .divide(quartzite_front::DivMode::Ceil, v.0, b, 0, &at),
            FnRound::Round => self
                .b
                .divide(quartzite_front::DivMode::Nearest, v.0, b, 0, &at),
            FnRound::Trunc => self.b.trunc_div(v.0, b, &at).0,
            FnRound::RoundEven => self.b.round_even_div(v.0, b, &at),
        };
        Ok((r, LirTy::I32))
    }
}

/// The unit of one typed `fn`: `@<sym>(<params: i32>.., <result addresses>..) -> void`.
///
/// # Errors
/// `Unsupported` naming the node form when the program is outside what is lowered.
pub fn fn_unit(input: &FnInput<'_>) -> Result<LirUnit, MidFailure> {
    let (space, bits) = input.space;
    let addr_ty = match bits {
        16 => LirTy::I16,
        32 => LirTy::I32,
        b => return Err(unsupported(format!("a {b}-bit address space"))),
    };
    let ir = input.ir;
    let mut b = FnBuilder {
        space,
        addr_ty,
        blocks: Vec::new(),
        cur: 0,
        locals: Vec::new(),
        reads: Vec::new(),
        angles: Vec::new(),
        latest: Vec::new(),
        results: Vec::new(),
        blocks_data: Vec::new(),
        next: 0,
    };
    b.new_block();
    let mut params = Vec::new();
    let mut sig = Vec::new();
    for _ in &ir.params {
        let v = Value(b.next);
        b.next += 1;
        sig.push(Param {
            value: v,
            ty: LirTy::I32,
        });
        params.push(v);
    }
    // one result block: the result of index k is stored at `out + 4 k` (the AAPCS has four registers)
    let out = Value(b.next);
    b.next += 1;
    if !ir.results.is_empty() {
        sig.push(Param {
            value: out,
            ty: addr_ty,
        });
    }
    let mut lo = Lower {
        b,
        ir,
        params,
        memo: vec![None; ir.nodes.len()],
        at: input.at.clone(),
    };
    for (k, r) in ir.results.iter().enumerate() {
        let (v, ty) = lo.node(*r)?;
        if ty != LirTy::I32 {
            return Err(unsupported("fn: a result of two words"));
        }
        let at = lo.at.clone();
        let addr = if k == 0 {
            out
        } else {
            let off = lo.b.def(addr_ty, Op::Iconst(4 * k as i128), &at);
            lo.b.def(
                addr_ty,
                Op::Arith {
                    op: ArithOp::Add,
                    mode: IntMode::Wrap,
                    a: out,
                    b: off,
                    site: None,
                },
                &at,
            )
        };
        lo.b.effect(
            Op::Store {
                space: space.clone(),
                class: MemClass::Plain,
                addr,
                value: v,
            },
            &at,
        );
    }
    let at = lo.at.clone();
    lo.b.end(Terminator::Ret(None), &at);
    let blocks = lo.b.blocks;
    let mut spans = Vec::new();
    let func = fn_of(input.sym, sig, blocks, &mut spans);
    Ok(LirUnit {
        name: input.unit.clone(),
        context: input.context.clone(),
        spaces: vec![LirSpace {
            name: space.clone(),
            bits,
            stack: false,
        }],
        data: Vec::new(),
        fns: vec![func],
        bounds: Vec::new(),
        ranges: Vec::new(),
        windows: Vec::new(),
        spans,
    })
}

fn fn_of(sym: &Symbol, params: Vec<Param>, blocks: Vec<BlockB>, rows: &mut Vec<SpanRow>) -> LirFn {
    let mut f = super::void_fn(sym, blocks, rows);
    f.params = params;
    f
}
