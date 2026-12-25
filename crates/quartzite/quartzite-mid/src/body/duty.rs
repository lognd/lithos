//! A `Duty3` written to a `Saturating<Pwm3>` group (quartzite 5.1a rules 6 and 11, decisions
//! N14-Q301, N14-L445 and N14-L461): `pwm.duty(svm(..)) commit at tim1.update;`.
//!
//! The value is the result block of a call of a built `fn` with the fields `a`, `b` and `c`, three
//! mantissas of one ratio scale `2^-f` of the period, or a name bound to one. Each channel's
//! mantissa `m` is clamped to `0..=hi` with `hi = floor(max 2^f)` (the bound rounded toward the
//! inside, N14-Q301), and the compare value is the nearest count of `m / 2^f` of the period with a
//! tie up, `(m n + 2^(f-1)) >> f` for `n` counts of the claim, or the reload plus one for a bound at
//! `100%` and `m = 2^f` (rule 6). The three compare registers are stored in channel order and then,
//! for a `Saturating` parameter, the two face bytes both take 1 when any channel was clamped and
//! 0 when none was (the face is the state after the last write, rule 11 (b)).
//!
//! A single channel takes a scalar duty the same way (N14-L491, speculative pending the owner's
//! ruling on N14-L480 item 4, option A): the result of a built `fn` with one plain field, a
//! `fixed<i16, frac: f>` ratio, is clamped to `0..=hi` (`hi` from the channel's `max:`, else `100%`),
//! converted, and stored with the face of a `Saturating` parameter. A `pct<u16>` literal needs no
//! such path: it is a ratio literal, converted exactly by the front.
//!
//! The compare must fit one `i32` word and the compare register; else the write is refused by name.

use quartzite_front::{ParamTy, Rich, Task};
use quartzite_lir::{IcmpPred, LirTy, MemClass, Op, ShiftBitOp, SpanPos, Symbol, UnaryOp, Value};
use regolith_diag::{Diagnostic, Span};
use regolith_num::Exact;

use super::call::parts;
use super::{Env, FieldBind, FnBuilder, PwmBind, int_ty, unsupported};
use crate::types::MidFailure;

/// The fields of a `Duty3`, in channel order.
const CHANNELS: [&str; 3] = ["a", "b", "c"];

/// The clamp bound and the compare conversion of one group, in integers.
struct Plan {
    /// The scale exponent `f` of the ratio (zero on a decimal scale).
    frac: u8,
    /// The decimal exponent `d` of the ratio (`pct<u16>` is 4; N14-L491), zero on a binary scale.
    dec: u8,
    /// The scale denominator `2^f 10^d`: the mantissa of a whole duty.
    den: i64,
    /// `hi = floor(max den)`.
    hi: i64,
    /// The counts of the claim: the reload, plus one in an edge count.
    counts: i64,
    /// `floor(B counts)` for `B = min(max, 100%)` when `B` is below `100%`: the stored compare never
    /// exceeds it (N14-L756). `None` at a bound of `100%`, whose full duty stores the reload plus one.
    cap: Option<i64>,
    /// `B = min(max, 100%)` as a reduced ratio `(num, den)` with `0 <= num <= den`.
    bound: (i128, i128),
    /// `den / 2`, the tie.
    half: i64,
    /// The compare of `den` when the bound is `100%`: the reload plus one.
    full: Option<i64>,
}

impl FnBuilder<'_> {
    /// `<param>.duty(<Duty3>) commit ..` to a three-channel group (see the module).
    #[allow(clippy::too_many_lines)]
    pub(super) fn duty_group(
        &mut self,
        bind: &PwmBind,
        value: &Rich,
        env: &Env<'_>,
        (at, span): (&SpanPos, &Span),
        task: &Task,
    ) -> Result<(), MidFailure> {
        let refuse =
            |why: String| unsupported(format!("task `{}`: a computed duty: {why}", task.name));
        let n = bind.writes.len();
        if n != 1 && n != 3 {
            return Err(refuse(format!(
                "a `Duty3` is written to a group of {n} channels, not three"
            )));
        }
        // a scalar duty on a single channel states no `max:` unless it is `Saturating`; the bound
        // is then `100%` (N14-L491, speculative)
        let full = Exact::one();
        let max = match (bind.max.as_ref(), n) {
            (Some(m), _) => m,
            (None, 1) => &full,
            (None, _) => return Err(refuse("the group states no `max:`".to_owned())),
        };
        let (block, fields) = self.duty_holder(value, env, at, task)?;
        if n == 3 {
            pct_duty3_refusal(&fields, task, span)?;
        }
        let fbs: Vec<&FieldBind> = if n == 1 {
            scalar_field(&fields).map(|f| vec![f]).map_err(&refuse)?
        } else {
            duty3_fields(&fields).map_err(&refuse)?.to_vec()
        };
        let plan = plan(bind, max, (fbs[0].frac, fbs[0].dec)).map_err(&refuse)?;
        let saturating = usize::try_from(bind.param)
            .ok()
            .and_then(|i| task.params.get(i))
            .is_some_and(|p| matches!(p.ty, ParamTy::Saturating(_)));
        if !saturating {
            let named: Vec<(String, &FieldBind)> = if n == 1 {
                vec![("duty".to_owned(), fbs[0])]
            } else {
                CHANNELS
                    .iter()
                    .zip(&fbs)
                    .map(|(c, f)| (format!("Duty3.{c}"), *f))
                    .collect()
            };
            check_interval(&named, &plan, task, span)?;
        }
        let width = bind.writes[0].bits;
        let vty = int_ty(width).ok_or_else(|| refuse(format!("a {width}-bit compare register")))?;
        let top = plan.full.unwrap_or(0).max(compare(&plan, plan.hi));
        if width < 32 && top >= 1_i64 << width {
            return Err(refuse(format!(
                "the compare value reaches {top}, past the {width}-bit compare register"
            )));
        }

        let zero = self.word(0, at);
        let mut any = zero;
        let mut stores = Vec::new();
        for fb in fbs {
            let addr = self.def(
                self.addr_ty,
                Op::Addr {
                    sym: block.clone(),
                    offset: u64::from(fb.offset),
                },
                at,
            );
            let m = self.def(LirTy::I32, self.load(addr), at);
            let clamped = self.clamp_word(m, 0, i128::from(plan.hi), at);
            let moved = self.icmp(IcmpPred::Ne, clamped, m, at);
            let one = self.word(1, at);
            let flag = self.select(moved, one, zero, at);
            any = self.bitv(ShiftBitOp::Or, any, flag, at);
            stores.push(self.compare_word(&plan, clamped, at));
        }
        for (w, cmp) in bind.writes.iter().zip(stores) {
            let value = if vty == LirTy::I32 {
                cmp
            } else {
                self.def(
                    vty,
                    Op::Unary {
                        op: UnaryOp::Trunc,
                        a: cmp,
                        site: None,
                    },
                    at,
                )
            };
            let addr = self.iconst(self.addr_ty, w.addr, at);
            let space = self.space.clone();
            self.effect(
                Op::Store {
                    space,
                    class: MemClass::Mmio1,
                    addr,
                    value,
                },
                at,
            );
        }
        let face = usize::try_from(bind.param)
            .ok()
            .and_then(|i| task.params.get(i))
            .filter(|p| matches!(p.ty, ParamTy::Saturating(_)));
        if let Some(p) = face {
            self.write_face(&format!("{}.sat.{}", env.unit, p.name), any, zero, at);
        }
        Ok(())
    }

    /// The fields and result block of the `Duty3` the write holds, or why it holds none.
    fn duty_holder(
        &mut self,
        value: &Rich,
        env: &Env<'_>,
        at: &SpanPos,
        task: &Task,
    ) -> Result<(Symbol, Vec<FieldBind>), MidFailure> {
        let refuse =
            |why: String| unsupported(format!("task `{}`: a computed duty: {why}", task.name));
        let holder = match value {
            Rich::Bound(h) => h.clone(),
            Rich::Call { callee, args } => {
                let h = Symbol::new(format!("duty.{}", self.results.len()));
                self.call(&h, callee, args, env, task.name.as_str(), at)?;
                h
            }
            _ => {
                return Err(refuse(
                    "the duty is not the result of a call of a built `fn`".to_owned(),
                ));
            }
        };
        let (_, block, ix) = self
            .results
            .iter()
            .find(|(h, _, _)| *h == holder)
            .cloned()
            .ok_or_else(|| refuse(format!("`{holder}` is no call result of a built `fn`")))?;
        let fields = env.fns.get(ix).map_or_else(Vec::new, |f| f.fields.clone());
        Ok((block, fields))
    }

    /// Both face bytes under `stem` take 1 when `any` is not zero, else 0.
    fn write_face(&mut self, stem: &str, any: Value, zero: Value, at: &SpanPos) {
        let hit = self.icmp(IcmpPred::Ne, any, zero, at);
        let on = self.iconst(LirTy::I8, 1, at);
        let off = self.iconst(LirTy::I8, 0, at);
        let flag = self.def(
            LirTy::I8,
            Op::Select {
                cond: hit,
                a: on,
                b: off,
            },
            at,
        );
        for half in ["pos", "neg"] {
            let sym = Symbol::new(format!("{stem}.{half}"));
            self.bss_item(&sym, 1);
            self.store_at(&sym, 0, flag, at);
        }
    }

    /// The compare value of the clamped mantissa `m`.
    fn compare_word(&mut self, plan: &Plan, m: Value, at: &SpanPos) -> Value {
        let counts = self.word(plan.counts, at);
        let prod = self.arith(super::ArithOp::Mul, m, counts, at);
        let half = self.word(plan.half, at);
        let sum = self.arith(super::ArithOp::Add, prod, half, at);
        // a decimal scale divides (the sum is not negative: the mantissa is clamped into 0..=hi)
        let cmp = if plan.dec == 0 {
            self.bits(ShiftBitOp::Ashr, sum, i64::from(plan.frac), at)
        } else {
            let den = self.word(plan.den, at);
            self.trunc_div(sum, den, at).0
        };
        let Some(full) = plan.full else {
            // the output duty never exceeds `B` (N14-L756)
            return match plan.cap {
                Some(cap) => {
                    let cap = self.word(cap, at);
                    let over = self.icmp(IcmpPred::Slt, cap, cmp, at);
                    self.select(over, cap, cmp, at)
                }
                None => cmp,
            };
        };
        let scale = self.word(plan.den, at);
        let at_full = self.icmp(IcmpPred::Eq, m, scale, at);
        let reload = self.word(full, at);
        self.select(at_full, reload, cmp, at)
    }
}

/// The compare value of the mantissa `m` at the plan, as the front converts a ratio.
fn compare(plan: &Plan, m: i64) -> i64 {
    let nearest = (m * plan.counts + plan.half).div_euclid(plan.den);
    plan.cap.map_or(nearest, |c| nearest.min(c))
}

/// The one field of a scalar duty written to a single channel, or why the value is none: a plain
/// `fixed<i16, frac: f>` ratio in one word, the same shape as one field of a `Duty3` (N14-L491,
/// speculative; the clamp, the conversion and the face are those of a `Duty3` channel).
fn scalar_field(fields: &[FieldBind]) -> Result<&FieldBind, String> {
    let [f] = fields else {
        return Err(format!(
            "a scalar duty on a single channel is one plain ratio, but the value has {} fields \
             (a `Duty3` goes to a group of three channels)",
            fields.len()
        ));
    };
    if let Some(u) = &f.unit {
        return Err(format!(
            "a scalar duty on a single channel is a plain ratio, but the value is of unit `{u}`"
        ));
    }
    if f.bytes != 4 {
        return Err("a scalar duty on a single channel is not stored in one word".to_owned());
    }
    Ok(f)
}

/// The three fields of a `Duty3`, or why the value is none.
fn duty3_fields(fields: &[FieldBind]) -> Result<[&FieldBind; 3], String> {
    let mut out = Vec::new();
    for n in CHANNELS {
        let f = fields
            .iter()
            .find(|f| f.name.as_str() == n)
            .ok_or_else(|| format!("the result is no `Duty3`: it has no field `{n}`"))?;
        if let Some(u) = &f.unit {
            return Err(format!(
                "a `Duty3` holds a plain ratio, but field `{n}` is of unit `{u}`"
            ));
        }
        if f.bytes != 4 {
            return Err(format!(
                "field `{n}` of the `Duty3` is not stored in one word"
            ));
        }
        out.push(f);
    }
    let [a, b, c] = <[&FieldBind; 3]>::try_from(out).map_err(|_| "a `Duty3` of three fields")?;
    if a.frac != b.frac || b.frac != c.frac {
        return Err("the fields of a `Duty3` are not at one scale".to_owned());
    }
    Ok([a, b, c])
}

/// `Q25517 pct_form_not_built`: a `Duty3` holds a binary ratio, so a field of a `pct` scale is
/// refused with both conversions printed (N14-L583; binary `Duty3` scales are N14-L643).
fn pct_duty3_refusal(fields: &[FieldBind], task: &Task, span: &Span) -> Result<(), MidFailure> {
    let Some(f) = CHANNELS
        .iter()
        .find_map(|n| fields.iter().find(|f| f.name.as_str() == *n && f.dec != 0))
    else {
        return Ok(());
    };
    let note = format!(
        "task `{}`: a `Duty3` holds a binary ratio, but field `{}` is of a `pct` scale, and a \
         decimal `Duty3` is not built; write the triple as binary fixed (`Duty3` of \
         `fixed<i16, frac: 13>` fields), or convert each field with `.to(fixed<i16, frac: 13>, .round, .sat)`",
        task.name, f.name
    );
    Err(MidFailure::User(vec![
        Diagnostic::new(super::code("Q25517"))
            .note(note)
            .span(span.clone()),
    ]))
}

/// A run-time duty on a plain `Pwm` or `Pwm3` group must be proved inside `0%..=B`, `B = min(max,
/// 100%)`, by the interval of its type or of the computation that made it (`Q25513`, N14-L756);
/// `.to(Duty, .round, .sat)` proves it by construction. A `Saturating<..>` handle states the clamp
/// and reports it on its face instead. One diagnostic lists every violating field, in channel order.
/// A binary scalar duty on a single channel is clamped by the port (defined, not refused); the
/// refusal covers a decimal scalar and every `Duty3` field.
fn scalar_binary_clamp(n: usize, f: &FieldBind) -> bool {
    n == 1 && f.dec == 0
}

fn check_interval(
    fields: &[(String, &FieldBind)],
    plan: &Plan,
    task: &Task,
    span: &Span,
) -> Result<(), MidFailure> {
    let bad: Vec<String> = fields
        .iter()
        .filter(|(_, f)| {
            !scalar_binary_clamp(fields.len(), f) && (f.lo < 0 || f.hi > i128::from(plan.hi))
        })
        .map(|(name, f)| {
            format!(
                "`{name}` is {}..={}",
                percent_text(f.lo, plan.den),
                percent_text(f.hi, plan.den)
            )
        })
        .collect();
    if bad.is_empty() {
        return Ok(());
    }
    let note = format!(
        "task `{}`: {}, against bound {} = min(max,100%); a plain `Pwm` channel takes 0%..={}; write \
         `.to(Duty, .round, .sat)`, narrow the interval, or pass a `Saturating<Pwm>` handle",
        task.name,
        bad.join(", "),
        percent_ratio(plan.bound),
        percent_ratio(plan.bound),
    );
    Err(MidFailure::User(vec![
        Diagnostic::new(super::code("Q25513"))
            .note(note)
            .span(span.clone()),
    ]))
}

/// The ratio `n / d` as an exact percent.
fn percent_ratio((n, d): (i128, i128)) -> String {
    match i64::try_from(d) {
        Ok(d) => percent_text(n, d),
        Err(_) => format!("{n}/{d}"),
    }
}

/// `m / den` as a percent, exactly: `8800` over `10000` is `88%`, `65535` is `655.35%`.
fn percent_text(m: i128, den: i64) -> String {
    let den = i128::from(den);
    let sign = if m < 0 { "-" } else { "" };
    let a = m.abs() * 100;
    let (whole, rest) = (a / den, a % den);
    if rest == 0 {
        return format!("{sign}{whole}%");
    }
    // the decimal expansion of rest/den terminates for a decimal den (10^k); a binary den is shown
    // as the exact ratio instead
    let mut digits = String::new();
    let mut r = rest;
    for _ in 0..12 {
        r *= 10;
        digits.push(char::from(b'0' + u8::try_from(r / den).unwrap_or(0)));
        r %= den;
        if r == 0 {
            return format!("{sign}{whole}.{digits}%");
        }
    }
    format!("{sign}{}/{}", m.abs(), den)
}

/// The integers of the clamp and the conversion; refused when one leaves a word.
fn plan(bind: &PwmBind, max: &Exact, (frac, dec): (u8, u8)) -> Result<Plan, String> {
    if dec != 0 && (frac != 0 || dec > 9) {
        return Err(format!(
            "the scalar duty scale 2^-{frac} 10^-{dec} is a decimal scale beside a binary one \
             (only `pct<u8>`, 10^-2, and `pct<u16>`, 10^-4, are built)"
        ));
    }
    if dec == 0 && (frac == 0 || frac > 30) {
        return Err(format!(
            "the `Duty3` ratio scale 2^-{frac} is not between 2^-1 and 2^-30"
        ));
    }
    let scale = super::field::scale_den(frac, dec)
        .ok_or_else(|| "the duty scale leaves 62 bits".to_owned())?;
    let (num, den) = parts(max).ok_or_else(|| "the bound `max` is not a rational".to_owned())?;
    let hi = i64::try_from((num * i128::from(scale)).div_euclid(den))
        .map_err(|_| "the bound `max` is past one word".to_owned())?
        .clamp(0, scale);
    let counts = i64::from(bind.take.arr) + i64::from(!bind.take.center);
    // `B = min(max, 100%)`, reduced, never below zero (N14-L756)
    let (bn, bd) = if num >= den {
        (1, 1)
    } else if num <= 0 {
        (0, 1)
    } else {
        let g = gcd(num, den);
        (num / g, den / g)
    };
    let cap = i64::try_from(bn * i128::from(counts) / bd)
        .map_err(|_| "the bound `max` is past one word".to_owned())?;
    let plan = Plan {
        frac,
        dec,
        den: scale,
        hi,
        counts,
        half: scale / 2,
        full: (hi == scale).then_some(i64::from(bind.take.arr) + 1),
        cap: (hi != scale).then_some(cap),
        bound: (bn, bd),
    };
    let widest = i128::from(hi) * i128::from(counts) + i128::from(plan.half);
    if widest >= 1_i128 << 31 {
        return Err(format!(
            "the compare value needs more than one 32-bit word (reload {})",
            bind.take.arr
        ));
    }
    Ok(plan)
}

/// The greatest common divisor of two positive integers.
const fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
