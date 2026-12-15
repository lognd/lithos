//! An encoder count handle of a task body (quartzite 12.1, B14.4): `let theta =
//! <count>.read().wind(<k>);`. The reading is the angle `(count * 2^16) / per_rev` as `rot2<u16>`;
//! `wind(k)` is its `k`-fold cover, `k * theta mod 2^16`. Both are exact when `per_rev` divides
//! 2^16, so the body is one load of the timer's counter register, one multiply by the whole number
//! `k * 2^16 / per_rev` and one mask to 16 bits. A count whose angle is not exact, or whose
//! product would leave 32 bits, is refused by name.

use quartzite_front::{ConstItem, ConstVal, Rich};
use quartzite_lir::{LirTy, MemClass, Op, SpanPos, Symbol, UnaryOp, Value};

use super::{ArithOp, Env, FnBuilder, ShiftBitOp, int_ty, unsupported};
use crate::types::MidFailure;

/// What an encoder `Sensor<auto>` parameter is bound to (IC-QZ bump N14-L453, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountBind {
    /// The parameter's index in the task.
    pub param: u32,
    /// The timer instance, for a message.
    pub timer: Symbol,
    /// The address space of the timer.
    pub space: Symbol,
    /// The address of the counter register.
    pub addr: u64,
    /// The counter's width in bits: 8, 16 or 32.
    pub reg_bits: u8,
    /// The width of the counts field in bits, from bit 0.
    pub width: u8,
    /// The counts per revolution.
    pub per_rev: u32,
}

/// The value of the `const` `name` as a whole number.
fn const_int(consts: &[ConstItem], name: &Symbol) -> Option<i64> {
    consts.iter().find_map(|c| match (&c.value, &c.name) {
        (Some(ConstVal::Int(n)), x) if x == name => Some(*n),
        _ => None,
    })
}

impl FnBuilder<'_> {
    /// `let <name> = <count>.read().wind(<k>);`: the wound angle of the counter, a `u16` in an `i32`.
    pub(super) fn wound_angle(
        &mut self,
        name: &Symbol,
        value: &Rich,
        env: &Env<'_>,
        task: &str,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let refuse = |why: String| unsupported(format!("task `{task}`: `{name}`: {why}"));
        let Rich::Wind { of, by } = value else {
            return Err(refuse("not a wound angle".to_owned()));
        };
        let Rich::Read { param } = &**of else {
            return Err(refuse("only a count read can be wound".to_owned()));
        };
        let c = env
            .counts
            .iter()
            .find(|c| c.param == *param)
            .ok_or_else(|| {
                refuse(format!(
                    "parameter {param} is neither a sensor on a sense chain nor an encoder count"
                ))
            })?;
        let k = const_int(env.consts, by)
            .filter(|k| *k > 0)
            .ok_or_else(|| refuse(format!("`{by}` is no positive whole `const`")))?;
        if c.per_rev == 0 || 65_536 % c.per_rev != 0 {
            return Err(refuse(format!(
                "{} counts per revolution do not divide 2^16, so the angle is not exact",
                c.per_rev
            )));
        }
        let m = k * i64::from(65_536 / c.per_rev);
        if m >= 1 << 15 {
            return Err(refuse(format!("the factor {m} of the cover is above 2^15")));
        }
        let ty = int_ty(c.reg_bits)
            .ok_or_else(|| refuse(format!("a {}-bit counter register", c.reg_bits)))?;
        let addr_ty = self.addr_ty;
        let addr = self.iconst(addr_ty, c.addr, at);
        let space = self.space.clone();
        let mut v = self.def(
            ty,
            Op::Load {
                space,
                class: MemClass::Mmio1,
                addr,
            },
            at,
        );
        if ty != LirTy::I32 {
            let op = Op::Unary {
                op: UnaryOp::Zext,
                a: v,
                site: None,
            };
            v = self.def(LirTy::I32, op, at);
        }
        if c.width < c.reg_bits {
            let field = self.word((1_i64 << c.width) - 1, at);
            v = self.bitv(ShiftBitOp::And, v, field, at);
        }
        let factor = self.word(m, at);
        let wide: Value = self.arith(ArithOp::Mul, v, factor, at);
        let mask = self.word(0xFFFF, at);
        let angle = self.bitv(ShiftBitOp::And, wide, mask, at);
        self.angles.push((name.clone(), angle));
        Ok(())
    }
}
