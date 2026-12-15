//! A task-body call of a built program `fn` (N14-L452): the scalars of the call as `i32` constants
//! and the address of one result block, per the ABI of [`super::fn_unit`] (N14-L450). The result
//! block is a `bss` item of the task's unit, one per call site: a body is not reentrant, and a
//! result is consumed in the release that made it.
//!
//! An argument must be a literal whose mantissa at the parameter's scale is a whole number inside
//! the parameter's proved interval; any other argument (a reading, an angle, a call result) needs a
//! scale conversion this build has not got (open hole H4) and is refused at the call.

use quartzite_front::{DeclTy, FnItem, Num, Rich, Ty};
use quartzite_lir::{DataKind, Init, LirData, LirTy, Op, Place, SpanPos, Symbol, Value};
use regolith_num::Exact;

use super::{Env, FnBuilder, unsupported};
use crate::types::MidFailure;

/// The scale of one scalar parameter of a built `fn`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamBind {
    /// The unit head of a quantity (`A`, `V`), `None` for a plain number.
    pub unit: Option<Symbol>,
    /// The scale exponent: the mantissa is the value times `2^frac`.
    pub frac: u8,
    /// The least mantissa the body is proved over.
    pub lo: i128,
    /// The greatest mantissa the body is proved over.
    pub hi: i128,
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
    /// The number of stored results (the result block is `4 n` bytes).
    pub results: usize,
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
            results: s.ir.results.len(),
        })
    }
}

fn param_bind(ty: &DeclTy, angle: bool, lo: i128, hi: i128) -> Result<ParamBind, String> {
    if angle {
        return Err("an angle parameter".to_owned());
    }
    let (unit, frac) = match ty {
        DeclTy::Scalar(Ty::Num(Num { frac, .. })) => (None, *frac),
        DeclTy::Quantity {
            unit,
            repr: Ty::Num(Num { frac, .. }),
        } => (Some(unit.clone()), *frac),
        DeclTy::Range { .. } => (None, 0),
        _ => return Err("a parameter that is not a number".to_owned()),
    };
    Ok(ParamBind { unit, frac, lo, hi })
}

/// The mantissa of a literal argument at the scale of `p`.
fn arg_mantissa(a: &Rich, p: &ParamBind) -> Result<i128, String> {
    let scale = Exact::from_int(1i64 << p.frac);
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
                "the argument is not a literal: a reading, an angle or a call result \
                needs its scale converted (open hole H4)"
                    .to_owned(),
            );
        }
    }
    .ok_or_else(|| "the argument overflows its scale".to_owned())?;
    let m = scaled.to_canonical().parse::<i128>().map_err(|_| {
        format!(
            "the argument is not a whole number of 2^-{} of its unit: the call would round it",
            p.frac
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
        callee: &Symbol,
        args: &[Rich],
        env: &Env<'_>,
        task: &str,
        at: &SpanPos,
    ) -> Result<(), MidFailure> {
        let refuse =
            |why: String| unsupported(format!("task `{task}`: the call of `{callee}`: {why}"));
        let f = env.fns.iter().find(|f| &f.name == callee).ok_or_else(|| {
            refuse("it is no built `fn` of the program (a std function has no lowering)".to_owned())
        })?;
        let params = f.params.as_ref().map_err(|why| refuse(why.clone()))?;
        let mut vals: Vec<Value> = Vec::new();
        for (k, (a, p)) in args.iter().zip(params).enumerate() {
            let m =
                arg_mantissa(a, p).map_err(|why| refuse(format!("argument {}: {why}", k + 1)))?;
            let m = i64::try_from(m).map_err(|_| refuse("a mantissa above 64 bits".to_owned()))?;
            vals.push(self.word(m, at));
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
