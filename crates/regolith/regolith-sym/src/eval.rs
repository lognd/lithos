//! Evaluation over bands and forward-mode automatic differentiation (lithos 4.9 `sym`).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use regolith_uncertain::{Band, ElemFn};

use crate::calc::d;
use crate::expr::{Expr, Func, Node, Sym, cmp_expr};
use crate::{Fuel, SymError};

/// The dimensionless unit `1`: a numeral of an expression, and a point or axis band built by
/// this crate, carry no unit (bands carry a runtime dimension since ~4DZ5DDC, lithos 4.4).
pub(crate) fn one() -> &'static regolith_units::Unit {
    static ONE: std::sync::OnceLock<regolith_units::Unit> = std::sync::OnceLock::new();
    ONE.get_or_init(|| {
        regolith_units::UnitTable::core()
            .expect("core unit table")
            .parse_unit("1")
            .expect("unit 1")
    })
}

/// Evaluate `e` as a band, each symbol read from `env`; every node spends one unit of `fuel`.
///
/// # Errors
/// `SymError::Unbound` for a symbol not in `env`; `SymError::Domain` when the band engine
/// refuses an operand (`1/x` over zero, `ln` of a non-positive band, `atan`); `SymError::Fuel`.
pub fn eval_band(e: &Expr, env: &[(Sym, Band<()>)], fuel: &mut Fuel) -> Result<Band<()>, SymError> {
    let mut memo = BTreeMap::new();
    eval_memo(e, env, fuel, &mut memo)
}

/// A tree ordered by its canonical structure: equal subtrees evaluate once (hash-consing at
/// evaluation time).
struct Key(Expr);
impl PartialEq for Key {
    fn eq(&self, o: &Key) -> bool {
        cmp_expr(&self.0, &o.0) == Ordering::Equal
    }
}
impl std::cmp::Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, o: &Key) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Key {
    fn cmp(&self, o: &Key) -> Ordering {
        cmp_expr(&self.0, &o.0)
    }
}

fn eval_memo(
    e: &Expr,
    env: &[(Sym, Band<()>)],
    fuel: &mut Fuel,
    memo: &mut BTreeMap<Key, Band<()>>,
) -> Result<Band<()>, SymError> {
    fuel.spend(1)?;
    let leaf = matches!(e.node(), Node::Num(_) | Node::Var(_));
    if !leaf && let Some(b) = memo.get(&Key(e.clone())) {
        return Ok(b.clone());
    }
    let out = eval_node(e, env, fuel, memo)?;
    if !leaf {
        memo.insert(Key(e.clone()), out.clone());
    }
    Ok(out)
}

fn eval_node(
    e: &Expr,
    env: &[(Sym, Band<()>)],
    fuel: &mut Fuel,
    memo: &mut BTreeMap<Key, Band<()>>,
) -> Result<Band<()>, SymError> {
    let mut eval_band =
        |x: &Expr, env: &[(Sym, Band<()>)], fuel: &mut Fuel| eval_memo(x, env, fuel, memo);
    Ok(match e.node() {
        Node::Num(x) => Band::exact(x.clone(), one()),
        Node::Var(v) => env
            .iter()
            .find(|(s, _)| s.same(v))
            .map(|(_, b)| b.clone())
            .ok_or_else(|| SymError::Unbound(v.label()))?,
        Node::Add(ts) => {
            let mut acc = eval_band(&ts[0], env, fuel)?;
            for t in &ts[1..] {
                acc = acc.add(&eval_band(t, env, fuel)?).map_err(dom)?;
            }
            acc
        }
        Node::Mul(ts) => {
            let mut acc = eval_band(&ts[0], env, fuel)?;
            for t in &ts[1..] {
                let b = eval_band(t, env, fuel)?;
                let w = b.wc();
                // a dimensionless exact factor scales; anything else multiplies (and the
                // product carries the product dimension)
                acc = if w.lo() == w.hi() && b.remainder().is_zero() && b.dim().is_dimensionless() {
                    acc.scale(&b.nominal())
                } else {
                    acc.mul::<(), ()>(&b).map_err(dom)?
                };
            }
            acc
        }
        Node::Pow(b, r) => {
            let x = eval_band(b, env, fuel)?;
            let base = match r.den() {
                1 => x,
                2 => x.apply(ElemFn::Sqrt).map_err(dom)?,
                _ => return Err(SymError::Domain(format!("{e}: root of order {}", r.den()))),
            };
            base.apply(ElemFn::Pow(r.num())).map_err(dom)?
        }
        Node::Fun(f, a) => {
            let x = eval_band(a, env, fuel)?;
            let g = match f {
                Func::Sin => ElemFn::Sin,
                Func::Cos => ElemFn::Cos,
                Func::Exp => ElemFn::Exp,
                Func::Ln => ElemFn::Ln,
                Func::Atan => ElemFn::Atan,
            };
            x.apply(g).map_err(dom)?
        }
    })
}

#[allow(clippy::needless_pass_by_value)]
pub(crate) fn dom(e: regolith_uncertain::BandError) -> SymError {
    SymError::Domain(format!("{e:?}"))
}

/// The value of `e` and its partials in the order of `at`, each a band over the sources of the
/// bands of `at` (lithos 4.10 IC-SYM). The partials are the exact derivatives evaluated over
/// the same bands, so they agree with [`d`] by construction.
///
/// # Errors
/// As [`eval_band`] (never `Fuel`); contract deviation: the 4.10 signature returns a bare pair, but the band
/// engine refuses some operands, so the refusal is returned rather than hidden.
pub fn ad_forward(e: &Expr, at: &[(Sym, Band<()>)]) -> Result<(Band<()>, Vec<Band<()>>), SymError> {
    // total without a fuel argument: the work is bounded by the size of `e` and of its partials
    let fuel = &mut Fuel::unlimited();
    let v = eval_band(e, at, fuel)?;
    let mut g = Vec::with_capacity(at.len());
    for (s, _) in at {
        let de = d(e, s);
        fuel.spend(de.size())?;
        g.push(eval_band(&de, at, fuel)?);
    }
    Ok((v, g))
}
