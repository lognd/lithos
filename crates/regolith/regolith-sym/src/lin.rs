//! Linearisation with the trusted residual bound (lithos 4.9 `sym`, quartzite s40.3).
//!
//! `A, B, C, D` are the exact partials evaluated at the operating point, bands over the
//! parameter sources of the box. The residual of row `i` encloses
//! `f_i(z, p) - f_i(z0, p) - J_i(p) (z - z0)` over every point of the box, computed in affine
//! arithmetic over at most `split` sub-boxes with one source per box axis. `J` is measured
//! against the residual, so a wrong derivative can only widen the bound.

use regolith_num::{Exact, Interval};
use regolith_uncertain::{Band, SourceBox, SourceId};

use crate::calc::d;
use crate::eval::{dom, eval_band, one};
use crate::expr::{Expr, Sym};
use crate::mech::{OdeSystem, axis_of};
use crate::{Fuel, SymError};

/// A matrix with a symbol per row and per column; the unit of entry `(i, j)` is the unit of
/// `row_syms[i]` per unit of `col_syms[j]` (stand-in for IC-STRUCT `Mat<T>` with per-row and
/// per-column units).
#[derive(Clone, Debug)]
pub struct Mat<T> {
    /// Row count.
    pub rows: usize,
    /// Column count.
    pub cols: usize,
    /// Entries, row-major.
    pub data: Vec<T>,
    /// The symbol of each row (its unit is the row unit).
    pub row_syms: Vec<Sym>,
    /// The symbol of each column (its unit is the column unit).
    pub col_syms: Vec<Sym>,
}

impl<T> Mat<T> {
    /// Entry `(i, j)`; `None` out of range.
    pub fn get(&self, i: usize, j: usize) -> Option<&T> {
        if i < self.rows && j < self.cols {
            self.data.get(i * self.cols + j)
        } else {
            None
        }
    }
}

/// An operating point: an exact value per state, input and fixed parameter.
#[derive(Clone, Debug, Default)]
pub struct Point {
    /// The values.
    pub values: Vec<(Sym, Exact)>,
}

impl Point {
    fn get(&self, s: &Sym) -> Option<&Exact> {
        self.values.iter().find(|(x, _)| x.same(s)).map(|(_, v)| v)
    }
}

/// The result of [`linearize`].
#[derive(Clone, Debug)]
pub struct Linearization {
    /// `df/dx` at the point.
    pub a: Mat<Band<()>>,
    /// `df/du` at the point.
    pub b: Mat<Band<()>>,
    /// `dg/dx` at the point.
    pub c: Mat<Band<()>>,
    /// `dg/du` at the point.
    pub d: Mat<Band<()>>,
    /// Per static row: an enclosure of `f(z) - f(z0) - J (z - z0)` over the box.
    pub residual: Vec<Interval<Exact>>,
    /// Per static row: an enclosure of `f(z0, p)` over the parameter box.
    pub equilibrium: Vec<Interval<Exact>>,
    /// Always `true`: the residual is an enclosure (lithos 4.9).
    pub conservative: bool,
}

type SubBox = Vec<(SourceId, Interval<Exact>)>;

fn half() -> Exact {
    Exact::ratio(1, 2).unwrap_or_else(|_| Exact::zero())
}

fn width(iv: &Interval<Exact>) -> Option<Exact> {
    iv.hi().checked_sub(iv.lo()).ok()
}

/// Bisect the widest axis until there are `split` boxes (at least one).
fn split_box(axes: &SubBox, split: u32) -> SubBox2 {
    let mut boxes: SubBox2 = vec![axes.clone()];
    while boxes.len() < split.max(1) as usize {
        // the widest axis over all boxes; the box holding it is bisected
        let mut best: Option<(usize, usize, Exact)> = None;
        for (bi, b) in boxes.iter().enumerate() {
            for (ai, (_, iv)) in b.iter().enumerate() {
                if let Some(w) = width(iv)
                    && best.as_ref().is_none_or(|(_, _, bw)| w > *bw)
                {
                    best = Some((bi, ai, w));
                }
            }
        }
        let Some((bi, ai, w)) = best else { break };
        if w.is_zero() {
            break;
        }
        let iv = boxes[bi][ai].1.clone();
        let Ok(mid) = iv
            .lo()
            .checked_add(iv.hi())
            .and_then(|s| s.checked_mul(&half()))
        else {
            break;
        };
        let (Ok(left), Ok(right)) = (
            Interval::new(iv.lo().clone(), mid.clone()),
            Interval::new(mid, iv.hi().clone()),
        ) else {
            break;
        };
        let mut other = boxes[bi].clone();
        boxes[bi][ai].1 = left;
        other[ai].1 = right;
        boxes.push(other);
    }
    boxes
}

type SubBox2 = Vec<SubBox>;

fn entry_band(
    e: &Expr,
    wrt: &Sym,
    env: &[(Sym, Band<()>)],
    fuel: &mut Fuel,
) -> Result<Band<()>, SymError> {
    let de = d(e, wrt);
    fuel.spend(de.size())?;
    eval_band(&de, env, fuel)
}

fn hull(a: &Interval<Exact>, b: &Interval<Exact>) -> Interval<Exact> {
    let lo = a.lo().min(b.lo()).clone();
    let hi = a.hi().max(b.hi()).clone();
    Interval::new(lo.clone(), hi).unwrap_or_else(|_| Interval::point(lo))
}

#[allow(clippy::too_many_lines)]
/// Linearise `f` at `at` over `over` (lithos 4.9 Linearisation).
///
/// A state or input symbol takes its value from `at` and, when the box has an axis named by its
/// label, ranges over that axis for the residual. Any other symbol is a parameter: a band over
/// its box axis, else the exact value in `at`. A box axis is matched to a symbol by
/// `SourceId::site() == Sym::label()`, its interval read in the symbol's own unit.
///
/// # Errors
/// `SymError::Unbound` for a symbol with neither a value nor an axis; `SymError::Domain` when
/// the band engine refuses an operand over the box; `SymError::Fuel` (`R26340
/// sym_fuel_exceeded`) when the work exceeds `fuel`.
pub fn linearize(
    f: &OdeSystem,
    at: &Point,
    over: &SourceBox,
    split: u32,
    fuel: Fuel,
) -> Result<Linearization, SymError> {
    let mut fuel = fuel;
    let fuel = &mut fuel;
    let z: Vec<Sym> = f.state.iter().chain(&f.input).cloned().collect();
    let mut z0 = Vec::with_capacity(z.len());
    for s in &z {
        let v = at.get(s).ok_or_else(|| SymError::Unbound(s.label()))?;
        z0.push(v.clone());
    }
    // parameters: every other symbol of f and g
    let mut params: Vec<Sym> = Vec::new();
    for e in f.f.iter().chain(f.output.iter().map(|(_, g)| g)) {
        for s in e.symbols() {
            if !z.iter().any(|x| x.same(&s)) && !params.iter().any(|x| x.same(&s)) {
                params.push(s);
            }
        }
    }
    // the axes that matter, and the fixed parameter values
    let mut axes: SubBox = Vec::new();
    for s in z.iter().chain(&params) {
        if let Some((id, iv)) = axis_of(over, s) {
            axes.push((id.clone(), iv.clone()));
        } else if params.iter().any(|p| p.same(s)) && at.get(s).is_none() {
            return Err(SymError::Unbound(s.label()));
        }
    }
    let band_of = |s: &Sym, sub: &SubBox, ranged: bool| -> Band<()> {
        let id = axis_of(over, s).map(|(id, _)| id.clone());
        if let (true, Some(id)) = (ranged, id)
            && let Some((_, iv)) = sub.iter().find(|(x, _)| *x == id)
        {
            return Band::authored(id, iv, one());
        }
        Band::exact(at.get(s).cloned().unwrap_or_else(Exact::zero), one())
    };
    // env at the point: z exact, parameters over `sub`
    let env_at = |sub: &SubBox| -> Vec<(Sym, Band<()>)> {
        let mut env: Vec<(Sym, Band<()>)> = z
            .iter()
            .map(|s| (s.clone(), band_of(s, sub, false)))
            .collect();
        env.extend(params.iter().map(|s| (s.clone(), band_of(s, sub, true))));
        env
    };
    let env0 = env_at(&axes);
    let jac = |rows: &[Expr], cols: &[Sym], row_syms: Vec<Sym>, fuel: &mut Fuel| {
        let mut data = Vec::with_capacity(rows.len() * cols.len());
        for r in rows {
            for c in cols {
                data.push(entry_band(r, c, &env0, fuel)?);
            }
        }
        Ok::<_, SymError>(Mat {
            rows: rows.len(),
            cols: cols.len(),
            data,
            row_syms,
            col_syms: cols.to_vec(),
        })
    };
    let xdot: Vec<Sym> = f.state.iter().map(Sym::dot).collect();
    let gs: Vec<Expr> = f.output.iter().map(|(_, g)| g.clone()).collect();
    let ys: Vec<Sym> = f.output.iter().map(|(y, _)| y.clone()).collect();
    let a = jac(&f.f, &f.state, xdot.clone(), fuel)?;
    let b = jac(&f.f, &f.input, xdot, fuel)?;
    let c = jac(&gs, &f.state, ys.clone(), fuel)?;
    let dm = jac(&gs, &f.input, ys, fuel)?;
    let mut equilibrium = Vec::with_capacity(f.f.len());
    for fi in &f.f {
        equilibrium.push(eval_band(fi, &env0, fuel)?.wc());
    }
    // the residual over each sub-box
    let parts: Vec<Expr> =
        f.f.iter()
            .flat_map(|fi| z.iter().map(|zj| d(fi, zj)))
            .collect();
    for p in &parts {
        fuel.spend(p.size())?;
    }
    let mut residual: Vec<Option<Interval<Exact>>> = vec![None; f.f.len()];
    for sub in split_box(&axes, split) {
        let env_p = env_at(&sub);
        let mut env_z: Vec<(Sym, Band<()>)> = z
            .iter()
            .map(|s| (s.clone(), band_of(s, &sub, true)))
            .collect();
        env_z.extend(params.iter().map(|s| (s.clone(), band_of(s, &sub, true))));
        for (i, fi) in f.f.iter().enumerate() {
            let mut r = eval_band(fi, &env_z, fuel)?
                .sub(&eval_band(fi, &env_p, fuel)?)
                .map_err(dom)?;
            for (j, s) in z.iter().enumerate() {
                let dz = band_of(s, &sub, true)
                    .sub(&Band::exact(z0[j].clone(), one()))
                    .map_err(dom)?;
                let jij = eval_band(&parts[i * z.len() + j], &env_p, fuel)?;
                r = r.sub(&jij.mul::<(), ()>(&dz).map_err(dom)?).map_err(dom)?;
            }
            let w = r.wc();
            residual[i] = Some(match &residual[i] {
                None => w,
                Some(h) => hull(h, &w),
            });
        }
    }
    let zero = Interval::point(Exact::zero());
    Ok(Linearization {
        a,
        b,
        c,
        d: dm,
        residual: residual
            .into_iter()
            .map(|r| r.unwrap_or_else(|| zero.clone()))
            .collect(),
        equilibrium,
        conservative: true,
    })
}
