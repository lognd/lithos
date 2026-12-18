//! `std.control.pid` lowered inline in a task body (lithos 4.12, decision N14-L459): the widened
//! exact law, one `i32` word per intermediate, proved on intervals before any code is emitted.
//!
//! The slice is the proportional-integral form of the ESC: `kd = 0`, `d_filter: .identity`, no
//! `r:` argument (so `b = c = 1`), `aw: back_calc(kb)` or `aw: clamp`. A mantissa is the value times
//! `2^frac`; `e` is the difference of two mantissas of `Q`, and `i` the stored mantissa of `U`.
//!
//! With `kp 2^(fu-fq) = np/dp`, `ki ts 2^(fu-fq) = a/b` and `kb ts = c/d` (all exact), every step is
//! an integer expression and each narrowing happens once, at a stored or returned value:
//!
//! - `P = np e + dp i` is `u_raw` in units of `1/dp`; `u5 = clamp(P, lo dp, hi dp)` is `u` exactly;
//! - the result is `round_even(u5 / dp)`, a mantissa of `U` stored in `@<unit>.pid.<name>`;
//! - `back_calc`: `dinum = A e + C (u5 - P)` over `D = lcm(b, d dp)`, `A = a D / b`,
//!   `C = c D / (d dp)`; `clamp`: `dinum = a e` over `D = b`;
//! - the hold zeroes `dinum` when the face reports a clamp in its direction (the two bytes
//!   `@<unit>.sat.<param>.pos` and `.neg`, written by the PWM write; D13) and, with both set, only
//!   when `di * st.i >= 0` (N14-L601; the signs are compared, no product is formed, and `st.i` is
//!   the value stored before this step);
//! - `i' = i + round_even(dinum / D)`, saturated at the range of `U` (`back_calc`) or at the limits
//!   (`clamp`); `i` is stored at +0 and `e` at +4 of the state item.
//!
//! Anything else is refused by name: a nonzero `kd`, a filter other than `.identity`, an `r:`
//! argument, a period the run line does not state, or an intermediate that does not fit one word.

use quartzite_front::{ConstItem, ConstVal, DeclTy, Num, ParamTy, Rich, Task, Ty};
use quartzite_lir::{
    ArithOp, DataKind, IcmpPred, Init, LirData, LirTy, MemClass, Op, Place, ShiftBitOp, SpanPos,
    Symbol, Value,
};
use regolith_diag::{Diagnostic, Span};
use regolith_num::Exact;

use super::call::{ParamBind, gcd, parts, round_even_i128};
use super::{Env, FieldBind, FnBuilder, state_symbol, unsupported};
use crate::types::MidFailure;

/// The callee this module lowers.
pub(super) const CALLEE: &str = "std.control.pid";

/// The anti-windup kind of the configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Aw {
    Clamp,
    /// `back_calc(kb)`, `kb` in 1/s.
    BackCalc(Exact),
}

/// The configuration, as the reader evaluated it.
struct Cfg {
    q_unit: Symbol,
    u_unit: Symbol,
    q: Num,
    u: Num,
    kp: Exact,
    ki: Exact,
    aw: Aw,
    lo: Exact,
    hi: Exact,
}

/// The integers of the law (see the module).
struct Plan {
    np: i128,
    dp: i128,
    a: i128,
    c: i128,
    d_den: i128,
    lo_m: i128,
    hi_m: i128,
    clamp_kind: bool,
    q: Num,
    q_unit: Symbol,
    u: Num,
    u_unit: Symbol,
}

fn field<'v>(args: &'v [(Option<Symbol>, ConstVal)], name: &str) -> Result<&'v ConstVal, String> {
    if args.iter().any(|(n, _)| n.is_none()) {
        return Err("an unnamed field of `PidCfg`: write each field by name".to_owned());
    }
    args.iter()
        .find(|(n, _)| n.as_ref().is_some_and(|n| n.as_str() == name))
        .map(|(_, v)| v)
        .ok_or_else(|| format!("the `PidCfg` states no `{name}`"))
}

fn exact_of(v: &ConstVal, what: &str) -> Result<Exact, String> {
    match v {
        ConstVal::Quantity { value, .. } => Ok(value.clone()),
        ConstVal::Int(i) => Ok(Exact::from_int(*i)),
        _ => Err(format!("`{what}` is not a number or a quantity")),
    }
}

fn num_of(t: &DeclTy) -> Option<(Symbol, Num)> {
    match t {
        DeclTy::Quantity {
            unit,
            repr: Ty::Num(n),
        } => Some((unit.clone(), *n)),
        _ => None,
    }
}

fn cfg_of(item: &ConstItem) -> Result<Cfg, String> {
    let name = &item.name;
    let Some(DeclTy::Named { name: head, args }) = &item.ty else {
        return Err(format!("`{name}` is no `PidCfg<Q, U>`"));
    };
    let (true, [q, u]) = (head.as_str() == "PidCfg", args.as_slice()) else {
        return Err(format!("`{name}` is no `PidCfg<Q, U>`"));
    };
    let (Some((q_unit, qn)), Some((u_unit, un))) = (num_of(q), num_of(u)) else {
        return Err(format!(
            "the `PidCfg` `{name}` is not over number quantities `Q` and `U`"
        ));
    };
    let Some(ConstVal::Call { name: ctor, args }) = &item.value else {
        return Err(format!(
            "the const `{name}` is not evaluated: the reader leaves a `PidCfg` whose `aw` is a bare \
             word unevaluated, so write the configuration in a form it evaluates"
        ));
    };
    if ctor.as_str() != "PidCfg" {
        return Err(format!(
            "the const `{name}` is `{ctor}(..)`, not `PidCfg(..)`"
        ));
    }
    let kd = exact_of(field(args, "kd")?, "kd")?;
    if !kd.is_zero() {
        return Err(
            "the derivative gain `kd` is not zero: the derivative term and its filter are not \
             lowered"
                .to_owned(),
        );
    }
    match field(args, "d_filter")? {
        ConstVal::Variant(v) if v.as_str() == "identity" => {}
        other => {
            return Err(format!(
                "`d_filter` is {other:?}: only `.identity` is lowered"
            ));
        }
    }
    if let Ok(w) = field(args, "setpoint_weight") {
        let one = |v: &ConstVal| matches!(v, ConstVal::Int(1));
        let plain = matches!(w, ConstVal::Call { args, .. }
            if args.len() == 2 && args.iter().all(|(_, v)| one(v)));
        if !plain {
            return Err(
                "`setpoint_weight` is not `SetpointWeight(b: 1, c: 1)`: it needs the reference `r:`"
                    .to_owned(),
            );
        }
    }
    let aw = match field(args, "aw")? {
        ConstVal::Variant(v) if v.as_str() == "clamp" => Aw::Clamp,
        ConstVal::Call { name, args } if name.as_str() == "back_calc" && args.len() == 1 => {
            Aw::BackCalc(exact_of(&args[0].1, "kb")?)
        }
        other => {
            return Err(format!(
                "`aw` is {other:?}: `clamp` or `back_calc(kb)` only"
            ));
        }
    };
    let ConstVal::Range { lo, hi, .. } = field(args, "limits")? else {
        return Err("`limits` is not a range `lo..=hi`".to_owned());
    };
    Ok(Cfg {
        q_unit,
        u_unit,
        q: qn,
        u: un,
        kp: exact_of(field(args, "kp")?, "kp")?,
        ki: exact_of(field(args, "ki")?, "ki")?,
        aw,
        lo: exact_of(lo, "limits.lo")?,
        hi: exact_of(hi, "limits.hi")?,
    })
}

/// `x` as a reduced fraction with a positive denominator.
fn frac_of(x: &Exact, what: &str) -> Result<(i128, i128), String> {
    let (n, d) = parts(x).ok_or_else(|| format!("`{what}` is not a rational number"))?;
    let g = gcd(n, d).max(1);
    Ok((n / g, d / g))
}

fn pow2(k: u32) -> Exact {
    Exact::from_int(1i64 << k)
}

fn scaled(x: &Exact, fu: u8, fq: u8) -> Result<Exact, String> {
    let r = if fu >= fq {
        x.checked_mul(&pow2(u32::from(fu - fq)))
    } else {
        x.checked_div(&pow2(u32::from(fq - fu)))
    };
    r.map_err(|_| "a gain overflows its scale".to_owned())
}

fn mul_exact(a: &Exact, b: &Exact) -> Result<Exact, String> {
    a.checked_mul(b).map_err(|_| "a gain overflows".to_owned())
}

fn lcm(a: i128, b: i128) -> Option<i128> {
    (a / gcd(a, b).max(1)).checked_mul(b)
}

/// The mantissa of a limit, which must be a whole number inside the range of `U`.
fn limit_m(x: &Exact, fu: u8, what: &str) -> Result<i128, String> {
    let m = x
        .checked_mul(&pow2(u32::from(fu)))
        .map_err(|_| format!("`{what}` overflows"))?;
    let (n, d) = frac_of(&m, what)?;
    if d != 1 {
        return Err(format!(
            "`{what}` is not a whole number of 2^-{fu} of `U`: the clamp would round it"
        ));
    }
    Ok(n)
}

/// `Q25517 pct_form_not_built` for a `pid` whose `Q` or `U` is a decimal scale (`pct<u16>`): its
/// gains and limits are binary mantissas (N14-L492). `None` for binary fixed.
fn pct_refusal(cfg: &Cfg, task: &Task, at: &SpanPos) -> Option<MidFailure> {
    if cfg.q.dec == 0 && cfg.u.dec == 0 {
        return None;
    }
    let span = match at {
        SpanPos::Source { path, line, col } => Span {
            file: path.clone(),
            line: *line,
            col: *col,
            end_line: *line,
            end_col: *col,
        },
        SpanPos::Generated(_) => Span {
            file: String::new(),
            line: 0,
            col: 0,
            end_line: 0,
            end_col: 0,
        },
    };
    let note = format!(
        "task `{}`: a `pid` over `pct` (`Q` or `U` is a decimal scale) is not built: its gains and \
         limits are binary mantissas; write `Q` and `U` as binary `fixed` and convert the channel \
         duty with `.to(Duty, .round, .sat)`",
        task.name
    );
    Some(MidFailure::User(vec![
        Diagnostic::new(super::code("Q25517")).note(note).span(span),
    ]))
}

fn plan(cfg: &Cfg, period: &Exact) -> Result<Plan, String> {
    // a decimal scale is refused with `Q25517` before the plan (`pct_refusal`); fail closed here too
    if cfg.q.dec != 0 || cfg.u.dec != 0 {
        return Err("a `pid` over a decimal scale is not built".to_owned());
    }
    let (fq, fu) = (cfg.q.frac, cfg.u.frac);
    let (np, dp) = frac_of(&scaled(&cfg.kp, fu, fq)?, "kp")?;
    let kits = scaled(&mul_exact(&cfg.ki, period)?, fu, fq)?;
    let (a, b) = frac_of(&kits, "ki * ts")?;
    let (c, d) = match &cfg.aw {
        Aw::Clamp => (0, 1),
        Aw::BackCalc(kb) => frac_of(&mul_exact(kb, period)?, "kb * ts")?,
    };
    let clamp_kind = cfg.aw == Aw::Clamp;
    let (lo, hi) = (
        limit_m(&cfg.lo, fu, "limits.lo")?.max(i128::from(cfg.u.lo)),
        limit_m(&cfg.hi, fu, "limits.hi")?.min(i128::from(cfg.u.hi)),
    );
    if lo > hi {
        return Err("the limits are empty over the range of `U`".to_owned());
    }
    let (den, num_a, num_c) = if clamp_kind {
        (b, a, 0)
    } else {
        let dd = d.checked_mul(dp).ok_or("`kb * ts` overflows")?;
        let den = lcm(b, dd).ok_or("the common denominator of the update overflows")?;
        let num_a = a
            .checked_mul(den / b)
            .ok_or("the integral gain, over the common denominator, overflows")?;
        let num_c = c
            .checked_mul(den / dd)
            .ok_or("the back-calculation gain, over the common denominator, overflows")?;
        (den, num_a, num_c)
    };
    Ok(Plan {
        np,
        dp,
        a: num_a,
        c: num_c,
        d_den: den,
        lo_m: lo,
        hi_m: hi,
        clamp_kind,
        q: cfg.q,
        q_unit: cfg.q_unit.clone(),
        u: cfg.u,
        u_unit: cfg.u_unit.clone(),
    })
}

type Iv = (i128, i128);

fn mul_iv(k: i128, (lo, hi): Iv) -> Iv {
    let (x, y) = (k * lo, k * hi);
    (x.min(y), x.max(y))
}

fn add_iv(a: Iv, b: Iv) -> Iv {
    (a.0 + b.0, a.1 + b.1)
}

fn clamp_iv(a: Iv, lo: i128, hi: i128) -> Iv {
    (a.0.clamp(lo, hi), a.1.clamp(lo, hi))
}

fn fits(i: Iv) -> bool {
    i.0 >= i128::from(i32::MIN) && i.1 <= i128::from(i32::MAX)
}

/// The interval proof: every intermediate of the call fits one `i32` word, or the first that does
/// not is named.
fn prove(p: &Plan) -> Result<(), String> {
    let one_word = |what: &str, i: Iv| {
        if fits(i) {
            Ok(())
        } else {
            Err(format!(
                "the {what} ranges over {}..={}, which needs more than one 32-bit word",
                i.0, i.1
            ))
        }
    };
    for (what, k) in [
        ("gain `kp`", p.np),
        ("denominator of `kp`", p.dp),
        ("integral gain over the common denominator", p.a),
        ("back-calculation gain over the common denominator", p.c),
        ("common denominator", p.d_den),
    ] {
        one_word(what, (k, k))?;
    }
    if p.d_den > 1 << 30 {
        return Err(format!(
            "the common denominator {} of the update is above 2^30: its rounded division would \
             need more than one 32-bit word",
            p.d_den
        ));
    }
    let (qlo, qhi) = (i128::from(p.q.lo), i128::from(p.q.hi));
    let e = (qlo - qhi, qhi - qlo);
    one_word("error `e`", e)?;
    let i = (i128::from(p.u.lo), i128::from(p.u.hi));
    let pp = add_iv(mul_iv(p.np, e), mul_iv(p.dp, i));
    one_word("product `np e`", mul_iv(p.np, e))?;
    one_word("product `dp i`", mul_iv(p.dp, i))?;
    one_word("sum `np e + dp i`", pp)?;
    let (lo5, hi5) = (p.lo_m * p.dp, p.hi_m * p.dp);
    one_word("output limits over `dp`", (lo5, hi5))?;
    let u5 = clamp_iv(pp, lo5, hi5);
    let diff = (u5.0 - pp.1, u5.1 - pp.0);
    one_word("difference `u - u_raw`", diff)?;
    let ae = mul_iv(p.a, e);
    one_word("integral term `A e`", ae)?;
    let cd = mul_iv(p.c, diff);
    one_word("back-calculation term `C (u - u_raw)`", cd)?;
    let dinum = add_iv(ae, cd);
    one_word("update numerator", dinum)?;
    let q = (
        round_even_i128(dinum.0, p.d_den),
        round_even_i128(dinum.1, p.d_den),
    );
    one_word("integrator step", q)?;
    one_word("integrator `i + step`", add_iv(i, q))
}

impl FnBuilder<'_> {
    /// `let <name> = std.control.pid(<e>, <cfg>, &<st>, <sat>);` inline (see the module).
    pub(super) fn pid_call(
        &mut self,
        name: &Symbol,
        args: &[Rich],
        env: &Env<'_>,
        task: &Task,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let refuse = |why: String| {
            unsupported(format!(
                "task `{}`: the call of `{CALLEE}` bound to `{name}`: {why}",
                task.name
            ))
        };
        let [e_arg, cfg_arg, state_arg, face_arg] = args else {
            return Err(refuse(if args.len() == 5 {
                "the reference argument `r:` is not lowered (the weights are `b = c = 1`)"
                    .to_owned()
            } else {
                format!("{} arguments for (e, cfg, &st, sat)", args.len())
            }));
        };
        let period = env
            .period_s
            .ok_or_else(|| refuse("the task has no run period to read `ts` from".to_owned()))?;
        let Rich::Bound(cfg_name) = cfg_arg else {
            return Err(refuse(
                "the configuration is not a named `const`".to_owned(),
            ));
        };
        let item = env
            .consts
            .iter()
            .find(|c| &c.name == cfg_name)
            .ok_or_else(|| refuse(format!("`{cfg_name}` is no const of the program")))?;
        let cfg = cfg_of(item).map_err(&refuse)?;
        if let Some(f) = pct_refusal(&cfg, task, at) {
            return Err(f);
        }
        let plan = plan(&cfg, period).map_err(&refuse)?;
        prove(&plan).map_err(&refuse)?;
        let Rich::Ref(st) = state_arg else {
            return Err(refuse("the state argument is not `&<state>`".to_owned()));
        };
        let agg = task
            .aggregates
            .iter()
            .find(|a| &a.name == st)
            .ok_or_else(|| refuse(format!("`{st}` is no aggregate `state` of the task")))?;
        let Rich::Sat { param } = face_arg else {
            return Err(refuse(
                "the face argument is not `<saturating>.sat`".to_owned(),
            ));
        };
        let face = usize::try_from(*param)
            .ok()
            .and_then(|i| task.params.get(i))
            .filter(|p| matches!(p.ty, ParamTy::Saturating(_)))
            .ok_or_else(|| {
                refuse(format!(
                    "parameter {param} is no `Saturating` parameter: the face has no bytes"
                ))
            })?;
        let state_sym = state_symbol(env.unit, &agg.name);
        let result_sym = Symbol::new(format!("{}.pid.{name}", env.unit));
        let pos_sym = Symbol::new(format!("{}.sat.{}.pos", env.unit, face.name));
        let neg_sym = Symbol::new(format!("{}.sat.{}.neg", env.unit, face.name));
        self.bss_item(&result_sym, 4);
        self.bss_item(&pos_sym, 1);
        self.bss_item(&neg_sym, 1);

        let e = self
            .pid_error(e_arg, &plan, env, at)
            .map_err(|why| refuse(format!("the error argument: {why}")))?;
        let out = self.pid_body(&plan, e, (&state_sym, &result_sym, &pos_sym, &neg_sym), at);
        let scale = FieldBind::word(name, plan.u_unit.clone(), plan.u.frac, plan.lo_m, plan.hi_m);
        self.scalars.push((name.clone(), out, scale));
        Ok(())
    }

    /// An item of `n` zero bytes, once per symbol.
    pub(super) fn bss_item(&mut self, sym: &Symbol, n: u64) {
        if self.blocks_data.iter().any(|d| &d.sym == sym) {
            return;
        }
        self.blocks_data.push(LirData {
            sym: sym.clone(),
            space: self.space.clone(),
            kind: DataKind::Bss,
            place: Place::Default,
            vectors: false,
            align: n.min(4),
            init: vec![Init::Zero(n)],
        });
    }

    /// `e`: the difference of two operands at the scale of `Q`, or one operand.
    fn pid_error(
        &mut self,
        arg: &Rich,
        p: &Plan,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<Value, String> {
        let bind = ParamBind {
            unit: Some(p.q_unit.clone()),
            frac: p.q.frac,
            dec: 0,
            lo: i128::from(p.q.lo),
            hi: i128::from(p.q.hi),
            angle: false,
        };
        match arg {
            Rich::Bin { op, l, r } if op.as_str() == "-" => {
                let a = self.argument(l, &bind, env, at)?;
                let b = self.argument(r, &bind, env, at)?;
                Ok(self.arith(ArithOp::Sub, a, b, at))
            }
            other => self.argument(other, &bind, env, at),
        }
    }

    fn load_at(&mut self, sym: &Symbol, offset: u64, ty: LirTy, at: &SpanPos) -> Value {
        let a = self.def(
            self.addr_ty,
            Op::Addr {
                sym: sym.clone(),
                offset,
            },
            at,
        );
        self.def(ty, self.load(a), at)
    }

    pub(super) fn store_at(&mut self, sym: &Symbol, offset: u64, value: Value, at: &SpanPos) {
        let addr = self.def(
            self.addr_ty,
            Op::Addr {
                sym: sym.clone(),
                offset,
            },
            at,
        );
        let space = self.space.clone();
        self.effect(
            Op::Store {
                space,
                class: MemClass::Plain,
                addr,
                value,
            },
            at,
        );
    }

    // frob:accept DUP002 because="straight-line builder calls of the one FnBuilder share a shape with its abs, round and sign helpers only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    /// `x` limited to `lo..=hi` (signed).
    pub(super) fn clamp_word(&mut self, x: Value, lo: i128, hi: i128, at: &SpanPos) -> Value {
        let lo = self.word(i64::try_from(lo).unwrap_or(i64::MIN), at);
        let hi = self.word(i64::try_from(hi).unwrap_or(i64::MAX), at);
        let below = self.icmp(IcmpPred::Slt, x, lo, at);
        let x = self.select(below, lo, x, at);
        let above = self.icmp(IcmpPred::Slt, hi, x, at);
        self.select(above, hi, x, at)
    }

    // frob:accept DUP002 because="straight-line builder calls of the one FnBuilder share a shape with its abs, round and sign helpers only; each computes something else and there is no shared behaviour to extract; drop when frob ~ZQQAAW6 ships"
    /// The straight-line code of one call over the proved `plan`.
    fn pid_body(
        &mut self,
        plan: &Plan,
        e: Value,
        (state, result, pos, neg): (&Symbol, &Symbol, &Symbol, &Symbol),
        at: &SpanPos,
    ) -> Value {
        let word = |this: &mut Self, n: i128| this.word(i64::try_from(n).unwrap_or(0), at);
        let iv = self.load_at(state, 0, LirTy::I32, at);
        let np = word(self, plan.np);
        let dp = word(self, plan.dp);
        let prop = self.arith(ArithOp::Mul, e, np, at);
        let integ = self.arith(ArithOp::Mul, iv, dp, at);
        let sum = self.arith(ArithOp::Add, prop, integ, at);
        let u5 = self.clamp_word(sum, plan.lo_m * plan.dp, plan.hi_m * plan.dp, at);
        let out = if plan.dp == 1 {
            u5
        } else {
            self.round_even_div(u5, dp, at)
        };
        self.store_at(result, 0, out, at);

        let ka = word(self, plan.a);
        let mut dinum = self.arith(ArithOp::Mul, e, ka, at);
        if !plan.clamp_kind {
            let diff = self.arith(ArithOp::Sub, u5, sum, at);
            let kc = word(self, plan.c);
            let back = self.arith(ArithOp::Mul, diff, kc, at);
            dinum = self.arith(ArithOp::Add, dinum, back, at);
        }
        // the hold: a clamp the face reports, in the direction of the step, zeroes it (4.12 step 7)
        let zero = self.word(0, at);
        let one = self.word(1, at);
        let zero8 = self.iconst(LirTy::I8, 0, at);
        let fp = self.load_at(pos, 0, LirTy::I8, at);
        let fn_ = self.load_at(neg, 0, LirTy::I8, at);
        let up = self.icmp(IcmpPred::Ne, fp, zero8, at);
        let dn = self.icmp(IcmpPred::Ne, fn_, zero8, at);
        let gt = self.icmp(IcmpPred::Slt, zero, dinum, at);
        let lt = self.icmp(IcmpPred::Slt, dinum, zero, at);
        let gt1 = self.select(gt, one, zero, at);
        let lt1 = self.select(lt, one, zero, at);
        let h1 = self.select(up, gt1, zero, at);
        let h2 = self.select(dn, lt1, zero, at);
        let mask = self.bitv(ShiftBitOp::Or, h1, h2, at);
        let hold = self.icmp(IcmpPred::Ne, mask, zero, at);
        let kept = self.select(hold, zero, dinum, at);
        // both set (N14-L601): the face lost the direction, so a step that shrinks |i| (the sign
        // of the step against the sign of the stored i, before this update) is not held; no
        // product is formed, only signs are compared
        let i_below = self.icmp(IcmpPred::Slt, iv, zero, at);
        let i_above = self.icmp(IcmpPred::Slt, zero, iv, at);
        let i_below1 = self.select(i_below, one, zero, at);
        let i_above1 = self.select(i_above, one, zero, at);
        let s1 = self.select(gt, i_below1, zero, at);
        let s2 = self.select(lt, i_above1, zero, at);
        let shrink = self.bitv(ShiftBitOp::Or, s1, s2, at);
        let dn_shrink = self.select(dn, shrink, zero, at);
        let both_shrink = self.select(up, dn_shrink, zero, at);
        let release = self.icmp(IcmpPred::Ne, both_shrink, zero, at);
        let dinum = self.select(release, dinum, kept, at);

        let step = if plan.d_den == 1 {
            dinum
        } else {
            let den = word(self, plan.d_den);
            self.round_even_div(dinum, den, at)
        };
        let next = self.arith(ArithOp::Add, iv, step, at);
        let (lo, hi) = if plan.clamp_kind {
            (plan.lo_m, plan.hi_m)
        } else {
            (i128::from(plan.u.lo), i128::from(plan.u.hi))
        };
        let next = self.clamp_word(next, lo, hi, at);
        self.store_at(state, 0, next, at);
        self.store_at(state, 4, e, at);
        out
    }
}
