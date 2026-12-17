//! A task-body call of a built program `fn` (N14-L452): the scalars of the call as `i32` constants
//! and the address of one result block, per the ABI of [`super::fn_unit`] (N14-L450). The result
//! block is a `bss` item of the task's unit, one per call site: a body is not reentrant, and a
//! result is consumed in the release that made it.
//!
//! An argument is one of: a literal whose mantissa at the parameter's scale is a whole number inside
//! the parameter's proved interval; a held angle (`.wind`) for an angle parameter, passed as the
//! `u16` it is; a reading of a sensor, converted exactly to the parameter's scale (N14-L457); or a
//! field of a held reference or of a call result (N14-L460), or a bound `pid` result (N14-L462). A
//! parameter that is a list takes a list `[a, b]` element by element; one that is an aggregate takes
//! a call result (nested or bound) field by field, each field converted to the scale of its
//! parameter (N14-L462). Any other argument is refused at the call, by name.
//!
//! The conversion of a reading is `round_even((a + b c) 2^f)` of the counts `c`, saturated at the
//! interval the body is proved over, in `i32` words: with `N_a` and `N_b` the whole numbers of
//! `a 2^f D` and `b 2^f D` for the least common denominator `D`, it is
//! `round_even((N_a + N_b c) / D)`. A conversion whose numerator does not fit one word is refused.

use quartzite_front::{DeclTy, FnItem, FnSummary, IrParam, Num, Rich, Ty};
use quartzite_lir::{
    ArithOp, DataKind, IcmpPred, Init, LirData, LirTy, Op, Place, SpanPos, Symbol, Value,
};
use regolith_num::Exact;

use super::field::{result_fields, scale_den};
use super::{Env, FieldBind, FnBuilder, SensorBind, unsupported};
use crate::types::MidFailure;

/// The scale of one scalar parameter of a built `fn`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamBind {
    /// The unit head of a quantity (`A`, `V`), `None` for a plain number.
    pub unit: Option<Symbol>,
    /// The binary scale exponent: the mantissa is the value times `2^frac` (and `10^dec`).
    pub frac: u8,
    /// The decimal scale exponent: the mantissa is the value times `10^dec` (and `2^frac`);
    /// 4 for `pct<u16>` (IC-QZ bump ~M1VJFXW, additive).
    pub dec: u8,
    /// The least mantissa the body is proved over.
    pub lo: i128,
    /// The greatest mantissa the body is proved over.
    pub hi: i128,
    /// A `rot2<u16>` angle: the mantissa is the count `0..=65535` (N14-L457).
    pub angle: bool,
}

/// How a declared parameter of a built `fn` is passed: one `i32` per scalar, per list element or
/// per field of an aggregate, in the order the front flattened it (`v[0]`, `v.alpha`; IC-QZ bump
/// N14-L462, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamShape {
    /// One number.
    Scalar(ParamBind),
    /// `[N]T`: one scale per element.
    List(Vec<ParamBind>),
    /// `Dq<T>` or `AlphaBeta<T>`: the field names and their scales.
    Aggregate(Vec<(Symbol, ParamBind)>),
}

/// A built `fn` as a task body calls it (IC-QZ bump N14-L452, additive).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnBind {
    /// The name in the source.
    pub name: Symbol,
    /// The function symbol, `fn.<name>.run`.
    pub sym: Symbol,
    /// The scalar parameters, or why a call cannot pass them (an aggregate or an angle).
    pub params: Result<Vec<ParamBind>, String>,
    /// The declared parameters by shape, or why a call cannot pass them (IC-QZ bump N14-L462,
    /// additive).
    pub shapes: Result<Vec<ParamShape>, String>,
    /// The number of stored results (the result block is `4 n` bytes).
    pub results: usize,
    /// The result fields a caller may read, one word each (IC-QZ bump N14-L460, additive).
    pub fields: Vec<FieldBind>,
}

/// The unit of a built `fn`: `fn.<name>`.
#[must_use]
pub fn fn_unit_name(name: &Symbol) -> Symbol {
    Symbol::new(format!("fn.{name}"))
}

/// The symbol of the function of a built `fn`: `fn.<name>.run`.
#[must_use]
pub fn fn_symbol(name: &Symbol) -> Symbol {
    Symbol::new(format!("fn.{name}.run"))
}

impl FnBind {
    /// The binding of a typed `fn`; `None` for one the front did not build.
    // frob:tests crates/quartzite/quartzite-mid/tests/graph.rs::a_typed_fn_binds_its_scalar_parameters_at_their_scale
    #[must_use]
    pub fn of(item: &FnItem) -> Option<FnBind> {
        let s = item.typed.as_ref()?;
        let scalars = item.params.len() == s.ir.params.len();
        let params = if scalars {
            item.params
                .iter()
                .zip(&s.ir.params)
                .map(|(p, ir)| param_bind(&p.ty, ir.angle, ir.lo, ir.hi))
                .collect()
        } else {
            Err("a parameter that is an array or an aggregate".to_owned())
        };
        Some(FnBind {
            name: item.name.clone(),
            sym: fn_symbol(&item.name),
            params,
            shapes: shapes_of(item, s),
            results: s.ir.results.len(),
            fields: result_fields(item, s),
        })
    }
}

/// The declared parameters of `item` by shape, from the names the front flattened them to.
fn shapes_of(item: &FnItem, s: &FnSummary) -> Result<Vec<ParamShape>, String> {
    let ir = &s.ir.params;
    let mut at = 0;
    let mut out = Vec::new();
    for p in &item.params {
        let (list, agg) = (format!("{}[", p.name), format!("{}.", p.name));
        let n = ir[at..]
            .iter()
            .take_while(|i| {
                i.name == p.name.as_str() || i.name.starts_with(&list) || i.name.starts_with(&agg)
            })
            .count();
        let group = &ir[at..at + n];
        at += n;
        let elem = match &p.ty {
            DeclTy::Array { elem, .. } => &**elem,
            DeclTy::Named { args, .. } if args.len() == 1 => &args[0],
            other => other,
        };
        let bind = |i: &IrParam| param_bind(elem, i.angle, i.lo, i.hi);
        out.push(match (&p.ty, group) {
            (_, [i]) if i.name == p.name.as_str() => ParamShape::Scalar(bind(i)?),
            (DeclTy::Array { len, .. }, g) if g.len() == *len as usize => {
                ParamShape::List(g.iter().map(bind).collect::<Result<_, _>>()?)
            }
            (DeclTy::Named { .. }, g) if !g.is_empty() => ParamShape::Aggregate(
                g.iter()
                    .map(|i| Ok((Symbol::new(&i.name[p.name.as_str().len() + 1..]), bind(i)?)))
                    .collect::<Result<_, String>>()?,
            ),
            _ => {
                return Err(format!(
                    "the parameter `{}` has a shape that is not lowered",
                    p.name
                ));
            }
        });
    }
    if at == ir.len() {
        Ok(out)
    } else {
        Err("the parameters do not flatten to the names of the declaration".to_owned())
    }
}

fn param_bind(ty: &DeclTy, angle: bool, lo: i128, hi: i128) -> Result<ParamBind, String> {
    if angle {
        return Ok(ParamBind {
            unit: None,
            frac: 0,
            dec: 0,
            lo,
            hi,
            angle,
        });
    }
    let (unit, frac, dec) = match ty {
        DeclTy::Scalar(Ty::Num(Num { frac, dec, .. })) => (None, *frac, *dec),
        DeclTy::Quantity {
            unit,
            repr: Ty::Num(Num { frac, dec, .. }),
        } => (Some(unit.clone()), *frac, *dec),
        DeclTy::Range { .. } => (None, 0, 0),
        _ => return Err("a parameter that is not a number".to_owned()),
    };
    Ok(ParamBind {
        unit,
        frac,
        dec,
        lo,
        hi,
        angle,
    })
}

/// The mantissa of a literal argument at the scale of `p`.
fn arg_mantissa(a: &Rich, p: &ParamBind) -> Result<i128, String> {
    let scale = Exact::from_int(
        scale_den(p.frac, p.dec)
            .ok_or_else(|| "the parameter's scale leaves 62 bits".to_owned())?,
    );
    let scaled = match (a, &p.unit) {
        (Rich::Int(i), None) => Exact::from_int(*i).checked_mul(&scale).ok(),
        (Rich::Quantity { value, unit }, Some(u)) if unit == u => value.checked_mul(&scale).ok(),
        (Rich::Quantity { unit, .. }, other) => {
            return Err(format!(
                "a quantity of unit `{unit}` where the parameter is {}",
                other
                    .as_ref()
                    .map_or("a plain number".to_owned(), |u| format!("of unit `{u}`"))
            ));
        }
        _ => {
            return Err(
                "the argument is not a literal, a held angle, a reading or a field: a list is not \
                passed"
                    .to_owned(),
            );
        }
    }
    .ok_or_else(|| "the argument overflows its scale".to_owned())?;
    let m = scaled.to_canonical().parse::<i128>().map_err(|_| {
        format!(
            "the argument is not a whole number of 2^-{} 10^-{} of its unit: the call would round it",
            p.frac, p.dec
        )
    })?;
    if m < p.lo || m > p.hi {
        return Err(format!(
            "the mantissa {m} is outside {}..={} the body is proved over",
            p.lo, p.hi
        ));
    }
    Ok(m)
}

impl FnBuilder<'_> {
    /// `let <name> = <fn>(<literals>);` as one call and one result block (see the module).
    pub(super) fn call(
        &mut self,
        name: &Symbol,
        callee: &Symbol,
        args: &[Rich],
        env: &Env<'_>,
        task: &str,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let refuse =
            |why: String| unsupported(format!("task `{task}`: the call of `{callee}`: {why}"));
        let (ix, f) = env
            .fns
            .iter()
            .enumerate()
            .find(|(_, f)| &f.name == callee)
            .ok_or_else(|| {
                refuse(
                    "it is no built `fn` of the program (a std function has no lowering)"
                        .to_owned(),
                )
            })?;
        let shapes = f.shapes.as_ref().map_err(|why| refuse(why.clone()))?;
        let mut vals: Vec<Value> = Vec::new();
        if args.len() != shapes.len() {
            return Err(refuse(format!(
                "{} arguments for {} parameters",
                args.len(),
                shapes.len()
            )));
        }
        for (k, (a, shape)) in args.iter().zip(shapes).enumerate() {
            let why = |why: String| refuse(format!("argument {}: {why}", k + 1));
            let a = match a {
                Rich::OrReturn(inner) => &**inner,
                other => other,
            };
            match shape {
                ParamShape::Scalar(p) => vals.push(self.argument(a, p, env, at).map_err(why)?),
                ParamShape::List(ps) => {
                    vals.extend(self.list_argument(a, ps, env, at).map_err(why)?);
                }
                ParamShape::Aggregate(fs) => {
                    let holder = self.holder(a, env, task, at, &refuse)?;
                    for (name, p) in fs {
                        vals.push(
                            self.field_argument(&holder, name, p, env, at)
                                .map_err(why)?,
                        );
                    }
                }
            }
        }
        if f.results > 0 {
            let sym = Symbol::new(format!("{}.call.{}", env.unit, self.blocks_data.len()));
            self.blocks_data.push(LirData {
                sym: sym.clone(),
                space: self.space.clone(),
                kind: DataKind::Bss,
                place: Place::Default,
                vectors: false,
                align: 4,
                init: vec![Init::Zero(4 * f.results as u64)],
            });
            self.results.push((name.clone(), sym.clone(), ix));
            let addr_ty: LirTy = self.addr_ty;
            vals.push(self.def(addr_ty, Op::Addr { sym, offset: 0 }, at));
        }
        self.effect(
            Op::Call {
                callee: f.sym.clone(),
                args: vals,
            },
            at,
        );
        Ok(())
    }
}

impl FnBuilder<'_> {
    /// The `i32` of each element of the list `a`, at the scale of its element.
    fn list_argument(
        &mut self,
        a: &Rich,
        ps: &[ParamBind],
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<Vec<Value>, String> {
        let Rich::List(items) = a else {
            return Err("the parameter is an array: pass a list `[..]`".to_owned());
        };
        if items.len() != ps.len() {
            return Err(format!(
                "a list of {} element{} for an array of {}",
                items.len(),
                if items.len() == 1 { "" } else { "s" },
                ps.len()
            ));
        }
        items
            .iter()
            .zip(ps)
            .enumerate()
            .map(|(k, (item, p))| {
                self.argument(item, p, env, at)
                    .map_err(|why| format!("element {k}: {why}"))
            })
            .collect()
    }

    /// The holder of an aggregate argument: a bound call result, or a nested call lowered now into
    /// a result block of its own.
    fn holder(
        &mut self,
        a: &Rich,
        env: &Env<'_>,
        task: &str,
        at: &SpanPos,
        refuse: &dyn Fn(String) -> MidFailure,
    ) -> Result<Symbol, MidFailure> {
        match a {
            Rich::Bound(h) => Ok(h.clone()),
            Rich::Call { callee, args } => {
                let h = Symbol::new(format!("arg.{}", self.results.len()));
                self.call(&h, callee, args, env, task, at)?;
                Ok(h)
            }
            _ => Err(refuse(
                "an aggregate parameter takes a call result, nested or bound".to_owned(),
            )),
        }
    }
}

impl FnBuilder<'_> {
    /// The `i32` of one argument at the scale of `p`.
    pub(super) fn argument(
        &mut self,
        a: &Rich,
        p: &ParamBind,
        env: &Env<'_>,
        at: &SpanPos,
    ) -> Result<Value, String> {
        let a = match a {
            Rich::OrReturn(inner) => &**inner,
            other => other,
        };
        if p.angle {
            let Rich::Bound(n) = a else {
                return Err("an angle parameter takes a held angle (`.wind`)".to_owned());
            };
            return self
                .angles
                .iter()
                .find(|(m, _)| m == n)
                .map(|(_, v)| *v)
                .ok_or_else(|| format!("`{n}` is no held angle"));
        }
        if let Rich::Bound(n) = a
            && let Some((_, word, fb)) = self.scalars.iter().find(|(m, _, _)| m == n).cloned()
        {
            return self
                .rescale(word, &fb, p, at)
                .map_err(|why| format!("`{n}`: {why}"));
        }
        if let Rich::Field { of, name } = a {
            let Rich::Bound(holder) = &**of else {
                return Err(
                    "a field of a value that is no held reference or call result".to_owned(),
                );
            };
            return self.field_argument(holder, name, p, env, at);
        }
        let reading = match a {
            Rich::Read { param } => {
                let ix = env
                    .sensors
                    .iter()
                    .position(|s| s.param == *param)
                    .ok_or_else(|| format!("parameter {param} is no sensor bound to a chain"))?;
                Some((ix, None))
            }
            Rich::Bound(n) => self
                .reads
                .iter()
                .find(|(m, _, _)| m == n)
                .map(|(_, ix, c)| (*ix, Some(*c))),
            _ => None,
        };
        let Some((ix, held)) = reading else {
            let m = arg_mantissa(a, p)?;
            let m = i64::try_from(m).map_err(|_| "a mantissa above 64 bits".to_owned())?;
            return Ok(self.word(m, at));
        };
        let bind = env
            .sensors
            .get(ix)
            .ok_or_else(|| "a reading of an unbound sensor".to_owned())?;
        let plan = plan_reading(bind, p)?;
        let counts = match held {
            Some(c) => c,
            None => self
                .counts(bind, at)
                .map_err(|_| "a converter of this width".to_owned())?,
        };
        Ok(self.convert_reading(counts, &plan, at))
    }

    /// `round_even((N_a + N_b c) / D)` of the counts, saturated where the plan says.
    fn convert_reading(&mut self, counts: Value, plan: &Plan, at: &SpanPos) -> Value {
        let nb = self.word(plan.nb, at);
        let na = self.word(plan.na, at);
        let slope = self.arith(ArithOp::Mul, counts, nb, at);
        let n = self.arith(ArithOp::Add, slope, na, at);
        let mut m = if plan.den == 1 {
            n
        } else {
            let d = self.word(plan.den, at);
            self.round_even_div(n, d, at)
        };
        if let Some(lo) = plan.clamp_lo {
            let k = self.word(lo, at);
            let below = self.icmp(IcmpPred::Slt, m, k, at);
            m = self.select(below, k, m, at);
        }
        if let Some(hi) = plan.clamp_hi {
            let k = self.word(hi, at);
            let above = self.icmp(IcmpPred::Slt, k, m, at);
            m = self.select(above, k, m, at);
        }
        m
    }
}

/// The exact conversion of a reading to a parameter, in `i32` words.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Plan {
    /// `N_a`: the numerator at zero counts.
    na: i64,
    /// `N_b`: the numerator per count.
    nb: i64,
    /// `D`: the common denominator, above zero.
    den: i64,
    /// The least mantissa, when the conversion can fall below it.
    clamp_lo: Option<i64>,
    /// The greatest mantissa, when the conversion can rise above it.
    clamp_hi: Option<i64>,
}

/// `x` as `num / den` with `den` above zero; `None` for a `pi` factor or past `i128`.
pub(super) fn parts(x: &Exact) -> Option<(i128, i128)> {
    let text = x.to_canonical();
    if text.contains("pi") {
        return None;
    }
    match text.split_once('/') {
        Some((n, d)) => Some((n.parse().ok()?, d.parse().ok()?)),
        None => decimal_parts(&text),
    }
}

/// A decimal `-12.375` as `-12375 / 1000`.
fn decimal_parts(text: &str) -> Option<(i128, i128)> {
    let (sign, body) = text.strip_prefix('-').map_or((1, text), |r| (-1, r));
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    let den = 10_i128.checked_pow(u32::try_from(frac.len()).ok()?)?;
    let num = format!("{whole}{frac}").parse::<i128>().ok()?;
    Some((sign * num, den))
}

pub(super) fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// `n / d` to the nearest whole number, a tie to the even one; `d` above zero.
pub(super) fn round_even_i128(n: i128, d: i128) -> i128 {
    let (q, r) = (n.div_euclid(d), n.rem_euclid(d));
    match (2 * r).cmp(&d) {
        std::cmp::Ordering::Less => q,
        std::cmp::Ordering::Greater => q + 1,
        std::cmp::Ordering::Equal => q + (q & 1),
    }
}

/// The conversion of the counts of `bind` to the mantissa of `p`, or why it is not lowered.
fn plan_reading(bind: &SensorBind, p: &ParamBind) -> Result<Plan, String> {
    match &p.unit {
        Some(u) if *u == bind.unit => {}
        other => {
            return Err(format!(
                "a reading of chain `{}` in `{}` where the parameter is {}",
                bind.chain,
                bind.unit,
                other
                    .as_ref()
                    .map_or("a plain number".to_owned(), |u| format!("of unit `{u}`"))
            ));
        }
    }
    let fit = |x: i128| i32::try_from(x).map_err(|_| "past one 32-bit word".to_owned());
    let words = |why: String| {
        format!(
            "the conversion of chain `{}` to a mantissa of 2^-{} needs more than one word ({why})",
            bind.chain, p.frac
        )
    };
    let scale = Exact::from_int(
        scale_den(p.frac, p.dec).ok_or_else(|| words("a scale past 62 bits".to_owned()))?,
    );
    let line = |x: &Exact| {
        x.checked_mul(&scale)
            .ok()
            .as_ref()
            .and_then(parts)
            .ok_or_else(|| words("not a rational".to_owned()))
    };
    let ((na, da), (nb, db)) = (line(&bind.value.a)?, line(&bind.value.b)?);
    let den = da / gcd(da, db) * db;
    let (na, nb) = (na * (den / da), nb * (den / db));
    let cmax = (1_i128 << bind.counts.min(64)) - 1;
    for x in [na, nb, na + nb * cmax, nb * cmax, den] {
        fit(x).map_err(words)?;
    }
    let ends = [
        round_even_i128(na, den),
        round_even_i128(na + nb * cmax, den),
    ];
    let (least, most) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
    let word = |x: i128| {
        fit(x)
            .map(i64::from)
            .map_err(|_| "a parameter past one word".to_owned())
    };
    Ok(Plan {
        na: word(na)?,
        nb: word(nb)?,
        den: word(den)?,
        clamp_lo: if least < p.lo {
            Some(word(p.lo)?)
        } else {
            None
        },
        clamp_hi: if most > p.hi { Some(word(p.hi)?) } else { None },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bind(unit: &str, counts: u8, a: &str, b: &str) -> SensorBind {
        let ex = |s: &str| Exact::from_canonical(s).expect("a canonical number");
        SensorBind {
            param: 0,
            chain: Symbol::new("chain"),
            unit: Symbol::new(unit),
            space: Symbol::new("mem"),
            addr: 0,
            reg_bits: 16,
            shift: 0,
            width: counts,
            counts,
            value: super::super::Affine { a: ex(a), b: ex(b) },
            bound: super::super::Affine {
                a: Exact::zero(),
                b: Exact::zero(),
            },
        }
    }

    fn param(unit: Option<&str>, frac: u8, lo: i128, hi: i128) -> ParamBind {
        ParamBind {
            unit: unit.map(Symbol::new),
            frac,
            dec: 0,
            lo,
            hi,
            angle: false,
        }
    }

    /// The mantissa of the exact value at `c`, saturated: the oracle of a plan.
    fn oracle(sensor: &SensorBind, p: &ParamBind, counts: i64) -> i128 {
        let step = (sensor.value.b)
            .checked_mul(&Exact::from_int(counts))
            .expect("mul");
        let exact = sensor.value.a.checked_add(&step).expect("add");
        let scaled = exact
            .checked_mul(&Exact::from_int(1 << p.frac))
            .expect("scale"); // the test params are binary
        let (num, den) = parts(&scaled).expect("a rational");
        round_even_i128(num, den).clamp(p.lo, p.hi)
    }

    fn planned(plan: &Plan, c: i64) -> i128 {
        let n = i128::from(plan.na) + i128::from(plan.nb) * i128::from(c);
        let m = round_even_i128(n, i128::from(plan.den));
        m.clamp(
            plan.clamp_lo.map_or(i128::MIN, i128::from),
            plan.clamp_hi.map_or(i128::MAX, i128::from),
        )
    }

    #[test]
    fn the_plan_of_a_reading_is_the_exact_rounded_and_saturated_mantissa() {
        // a shunt-like line with a non-dyadic slope and a negative offset, ties included
        let cases = [
            ("-1.65", "0.0008056640625", 12, 11, -2048, 2047),
            ("-7/3", "33/4099", 12, 4, -5000, 5000),
            ("0", "1/3", 10, 4, -100, 100),
            ("2.5", "-0.0025", 8, 3, -4, 6),
        ];
        for (a, b, bits, frac, lo, hi) in cases {
            let (s, p) = (bind("A", bits, a, b), param(Some("A"), frac, lo, hi));
            let plan = plan_reading(&s, &p).expect("one word");
            for c in 0..(1_i64 << bits) {
                assert_eq!(planned(&plan, c), oracle(&s, &p, c), "{a} {b} at {c}");
            }
        }
    }

    #[test]
    fn a_clamp_is_planned_only_where_the_range_is_reached() {
        let s = bind("A", 8, "0", "0.25");
        let wide = plan_reading(&s, &param(Some("A"), 0, -100, 100)).expect("plan");
        assert_eq!((wide.clamp_lo, wide.clamp_hi), (None, None));
        let tight = plan_reading(&s, &param(Some("A"), 0, 5, 40)).expect("plan");
        assert_eq!((tight.clamp_lo, tight.clamp_hi), (Some(5), Some(40)));
    }

    #[test]
    fn a_unit_mismatch_is_refused_by_name() {
        let s = bind("A", 12, "0", "1/3");
        let err = plan_reading(&s, &param(Some("V"), 0, 0, 9)).expect_err("unit");
        assert!(
            err.contains("in `A` where the parameter is of unit `V`"),
            "{err}"
        );
        let err = plan_reading(&s, &param(None, 0, 0, 9)).expect_err("plain");
        assert!(err.contains("a plain number"), "{err}");
    }

    #[test]
    fn a_second_word_is_refused_by_name() {
        let big = bind("A", 12, "0", "1/3");
        let err = plan_reading(&big, &param(Some("A"), 30, 0, 9)).expect_err("two words");
        assert!(err.contains("needs more than one word"), "{err}");
    }
}
