//! `BandExpr` and the comparison at `at wc` (lithos 4.4, Comparison at `at wc`).

use regolith_num::{Exact, Interval};

use crate::band::Coef;
use crate::elem::{abs, div, radd};
use crate::{Band, BandError, CmpOp, ElemFn, SourceClass, SourceId, Verdict};

/// A claim expression the engine can re-evaluate at a witness point.
#[derive(Clone, Debug)]
pub enum BandExpr {
    /// A band.
    Leaf(Box<Band<()>>),
    /// `a + b`.
    Add(Box<BandExpr>, Box<BandExpr>),
    /// `a - b`.
    Sub(Box<BandExpr>, Box<BandExpr>),
    /// `a * b`.
    Mul(Box<BandExpr>, Box<BandExpr>),
    /// `a / b`.
    Div(Box<BandExpr>, Box<BandExpr>),
    /// `k * a`.
    Scale(Box<BandExpr>, Exact),
    /// `-a`.
    Neg(Box<BandExpr>),
    /// `f(a)`.
    Apply(Box<BandExpr>, ElemFn),
    /// `max(a, b)`.
    Max(Box<BandExpr>, Box<BandExpr>),
    /// `min(a, b)`.
    Min(Box<BandExpr>, Box<BandExpr>),
}

impl BandExpr {
    /// A leaf.
    pub fn leaf(b: Band<()>) -> BandExpr {
        BandExpr::Leaf(Box::new(b))
    }

    /// `a + b`.
    #[allow(clippy::should_implement_trait)]
    pub fn add(a: BandExpr, b: BandExpr) -> BandExpr {
        BandExpr::Add(Box::new(a), Box::new(b))
    }

    /// `a - b`.
    #[allow(clippy::should_implement_trait)]
    pub fn sub(a: BandExpr, b: BandExpr) -> BandExpr {
        BandExpr::Sub(Box::new(a), Box::new(b))
    }

    /// `a * b`.
    #[allow(clippy::should_implement_trait)]
    pub fn mul(a: BandExpr, b: BandExpr) -> BandExpr {
        BandExpr::Mul(Box::new(a), Box::new(b))
    }

    /// `a / b`.
    #[allow(clippy::should_implement_trait)]
    pub fn div(a: BandExpr, b: BandExpr) -> BandExpr {
        BandExpr::Div(Box::new(a), Box::new(b))
    }

    /// `k * a`.
    pub fn scale(a: BandExpr, k: Exact) -> BandExpr {
        BandExpr::Scale(Box::new(a), k)
    }

    /// `-a`.
    #[allow(clippy::should_implement_trait)]
    pub fn neg(a: BandExpr) -> BandExpr {
        BandExpr::Neg(Box::new(a))
    }

    /// `f(a)`.
    pub fn apply(a: BandExpr, f: ElemFn) -> BandExpr {
        BandExpr::Apply(Box::new(a), f)
    }

    /// `max(a, b)`.
    pub fn max(a: BandExpr, b: BandExpr) -> BandExpr {
        BandExpr::Max(Box::new(a), Box::new(b))
    }

    /// `min(a, b)`.
    pub fn min(a: BandExpr, b: BandExpr) -> BandExpr {
        BandExpr::Min(Box::new(a), Box::new(b))
    }

    fn eval_with(&self, leaf: &dyn Fn(&Band<()>) -> Band<()>) -> Result<Band<()>, BandError> {
        Ok(match self {
            BandExpr::Leaf(b) => leaf(b),
            BandExpr::Add(a, b) => a.eval_with(leaf)?.add(&b.eval_with(leaf)?)?,
            BandExpr::Sub(a, b) => a.eval_with(leaf)?.sub(&b.eval_with(leaf)?)?,
            BandExpr::Mul(a, b) => a.eval_with(leaf)?.mul(&b.eval_with(leaf)?)?,
            BandExpr::Div(a, b) => a.eval_with(leaf)?.div(&b.eval_with(leaf)?)?,
            BandExpr::Scale(a, k) => a.eval_with(leaf)?.scale(k),
            BandExpr::Neg(a) => a.eval_with(leaf)?.neg(),
            BandExpr::Apply(a, f) => a.eval_with(leaf)?.apply(*f)?,
            BandExpr::Max(a, b) => a.eval_with(leaf)?.max(&b.eval_with(leaf)?)?,
            BandExpr::Min(a, b) => a.eval_with(leaf)?.min(&b.eval_with(leaf)?)?,
        })
    }

    /// The band of the expression.
    ///
    /// # Errors
    /// A refusal of any step (`R25414 operand_outside_domain`, `R25301 kind_mismatch`, ...).
    pub fn eval(&self) -> Result<Band<()>, BandError> {
        self.eval_with(&Clone::clone)
    }

    /// `V(p)`: the expression re-evaluated with every design source of `point` replaced by its
    /// exact value; enclosure sources keep their full range.
    ///
    /// # Errors
    /// As [`BandExpr::eval`].
    pub fn eval_at(&self, point: &[(SourceId, Exact)]) -> Result<Band<()>, BandError> {
        self.eval_with(&|b| b.at_point(point))
    }
}

/// The unit-disc point of a `Disc(u, v)` coefficient: `(u, v)` scaled onto the rim.
fn disc_point(u: &Exact, v: &Exact) -> (Exact, Exact) {
    let n = radd(&abs(u), &abs(v));
    if n.is_zero() {
        (Exact::zero(), Exact::zero())
    } else if u.pi_pow() == v.pi_pow() {
        (div(u, &n), div(v, &n))
    } else if abs(u) >= abs(v) {
        // mixed pi powers: the rim point of the dominant coordinate (exact)
        (Exact::from_int(i64::from(u.signum())), Exact::zero())
    } else {
        (Exact::zero(), Exact::from_int(i64::from(v.signum())))
    }
}

/// `e` on the upper side, `-e` on the lower side.
fn on_side(e: Exact, upper: bool) -> Exact {
    if upper { e } else { -e }
}

/// The witness coordinates of one coefficient: one for a box, two for a disc.
fn coef_point(coef: &Coef, upper: bool) -> Vec<Exact> {
    match coef {
        Coef::Box(a) => vec![on_side(Exact::from_int(i64::from(a.signum())), upper)],
        Coef::Disc(u, v) => {
            let (pu, pv) = disc_point(u, v);
            vec![on_side(pu, upper), on_side(pv, upper)]
        }
    }
}

/// The upper witness point `p+` (or `p-` when `upper` is false) of a band (lithos 4.4).
fn witness(x: &Band<()>, upper: bool) -> Vec<(SourceId, Exact)> {
    let mut out = Vec::new();
    for (id, t) in x.terms() {
        if t.class == SourceClass::Design {
            out.extend(
                coef_point(&t.coef, upper)
                    .into_iter()
                    .map(|e| (id.clone(), e)),
            );
        }
    }
    out
}

/// The comparison at `at wc` of `expr OP limit`: one witness point, no search (lithos 4.4).
/// `limit` is in the coherent SI unit of the expression's dimension.
///
/// # Errors
/// A refusal while evaluating the expression.
pub fn compare(expr: &BandExpr, op: CmpOp, limit: &Exact) -> Result<Verdict, BandError> {
    let x = expr.eval()?;
    let w = x.wc();
    let proved = match op {
        CmpOp::Le => w.hi() <= limit,
        CmpOp::Lt => w.hi() < limit,
        CmpOp::Ge => w.lo() >= limit,
        CmpOp::Gt => w.lo() > limit,
    };
    if proved {
        return Ok(Verdict::Proved);
    }
    let upper = matches!(op, CmpOp::Le | CmpOp::Lt);
    let point = witness(&x, upper);
    let v = expr.eval_at(&point)?.wc();
    let refuted = match op {
        CmpOp::Le => (v.lo() > limit).then(|| v.lo().clone()),
        CmpOp::Lt => (v.lo() >= limit).then(|| v.lo().clone()),
        CmpOp::Ge => (v.hi() < limit).then(|| v.hi().clone()),
        CmpOp::Gt => (v.hi() <= limit).then(|| v.hi().clone()),
    };
    Ok(match refuted {
        Some(value) => Verdict::Refuted { point, value },
        None => Verdict::Unproved(w),
    })
}

/// `expr.within(lo..=hi)`: the upper side first, then the lower (lithos 4.4).
///
/// # Errors
/// A refusal while evaluating the expression.
pub fn compare_within(expr: &BandExpr, range: &Interval<Exact>) -> Result<Verdict, BandError> {
    let up = compare(expr, CmpOp::Le, range.hi())?;
    if matches!(up, Verdict::Refuted { .. }) {
        return Ok(up);
    }
    let down = compare(expr, CmpOp::Ge, range.lo())?;
    Ok(match (up, down) {
        (_, d @ Verdict::Refuted { .. }) | (d @ Verdict::Refuted { .. }, _) => d,
        (Verdict::Proved, Verdict::Proved) => Verdict::Proved,
        (Verdict::Unproved(w), _) | (_, Verdict::Unproved(w)) => Verdict::Unproved(w),
    })
}
