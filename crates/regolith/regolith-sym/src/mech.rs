//! Equations of motion: Euler-Lagrange, Hamilton, Legendre, first-order reduction (lithos 4.9).

use regolith_uncertain::{Band, SourceBox};

use crate::calc::{Condition, cancel, d, subst};
use crate::eval::{eval_band, one};
use crate::expr::{Expr, Sym, product, sum};
use crate::{Fuel, SymError};

/// An equation `lhs = rhs`.
#[derive(Clone, Debug)]
pub struct Eq {
    /// Left side.
    pub lhs: Expr,
    /// Right side.
    pub rhs: Expr,
}

impl Eq {
    /// `lhs - rhs`.
    pub fn residual(&self) -> Expr {
        self.lhs.sub(&self.rhs)
    }
}

/// A Lagrangian `L(q, qdot, t)` with generalised forces; `qdot[i]` is `q[i].dot()`.
#[derive(Clone, Debug)]
pub struct Lagrangian {
    /// `L`.
    pub l: Expr,
    /// Generalised coordinates.
    pub q: Vec<Sym>,
    /// Their velocities, `q[i].dot()`.
    pub qdot: Vec<Sym>,
    /// Time.
    pub t: Sym,
    /// Generalised forces `Q_i` (missing entries are zero).
    pub q_ext: Vec<Expr>,
}

/// A Hamiltonian `H(q, p, t)`.
#[derive(Clone, Debug)]
pub struct Hamiltonian {
    /// `H`.
    pub h: Expr,
    /// Coordinates.
    pub q: Vec<Sym>,
    /// Conjugate momenta.
    pub p: Vec<Sym>,
    /// Time.
    pub t: Sym,
}

/// `x_dot = f(x, u)` with outputs `y = g(x, u)`.
#[derive(Clone, Debug)]
pub struct OdeSystem {
    /// The state `x`.
    pub state: Vec<Sym>,
    /// The inputs `u`; [`to_first_order`] leaves it empty for the caller to name.
    pub input: Vec<Sym>,
    /// `f`, one row per state, in state order.
    pub f: Vec<Expr>,
    /// The outputs: a name and `g`; [`to_first_order`] sets `y = x`.
    pub output: Vec<(Sym, Expr)>,
    /// The side conditions of the reduction (`det != 0` of the solved mass matrix).
    pub guards: Vec<Condition>,
}

fn spend(fuel: &mut Fuel, e: &Expr) -> Result<(), SymError> {
    fuel.spend(e.size())
}

fn total_dt(e: &Expr, q: &[Sym], qdot: &[Sym], t: &Sym, fuel: &mut Fuel) -> Result<Expr, SymError> {
    let mut terms = vec![d(e, t)];
    for (qi, vi) in q.iter().zip(qdot) {
        terms.push(d(e, qi).mul(&Expr::var(vi)));
        terms.push(d(e, vi).mul(&Expr::var(&vi.dot())));
    }
    let out = sum(terms);
    spend(fuel, &out)?;
    Ok(out)
}

/// `d/dt(dL/dqdot_i) - dL/dq_i = Q_i`, one equation per coordinate; the accelerations are
/// `qdot[i].dot()`.
///
/// # Errors
/// `SymError::Shape` when `q` and `qdot` differ in length or `q_ext` is longer; `SymError::Fuel`.
pub fn euler_lagrange(l: &Lagrangian, fuel: Fuel) -> Result<Vec<Eq>, SymError> {
    let mut fuel = fuel;
    if l.q.len() != l.qdot.len() || l.q_ext.len() > l.q.len() {
        return Err(SymError::Shape(
            "euler_lagrange: q, qdot, q_ext lengths".into(),
        ));
    }
    let mut out = Vec::with_capacity(l.q.len());
    for i in 0..l.q.len() {
        let p = d(&l.l, &l.qdot[i]);
        spend(&mut fuel, &p)?;
        let dl = d(&l.l, &l.q[i]);
        spend(&mut fuel, &dl)?;
        let lhs = total_dt(&p, &l.q, &l.qdot, &l.t, &mut fuel)?.sub(&dl);
        let rhs = l.q_ext.get(i).cloned().unwrap_or_else(|| Expr::int(0));
        out.push(Eq { lhs, rhs });
    }
    Ok(out)
}

/// `qdot_i = dH/dp_i`, `pdot_i = -dH/dq_i`.
///
/// # Errors
/// `SymError::Shape` when `q` and `p` differ in length; `SymError::Fuel`.
pub fn hamilton(h: &Hamiltonian, fuel: Fuel) -> Result<Vec<Eq>, SymError> {
    let mut fuel = fuel;
    if h.q.len() != h.p.len() {
        return Err(SymError::Shape("hamilton: q and p lengths".into()));
    }
    let mut out = Vec::with_capacity(2 * h.q.len());
    for (qi, pi) in h.q.iter().zip(&h.p) {
        let a = d(&h.h, pi);
        spend(&mut fuel, &a)?;
        out.push(Eq {
            lhs: Expr::var(&qi.dot()),
            rhs: a,
        });
    }
    for (qi, pi) in h.q.iter().zip(&h.p) {
        let b = d(&h.h, qi).neg();
        spend(&mut fuel, &b)?;
        out.push(Eq {
            lhs: Expr::var(&pi.dot()),
            rhs: b,
        });
    }
    Ok(out)
}

/// The determinant by cofactor expansion along the first row (fuel per minor).
pub(crate) fn det(m: &[Vec<Expr>], fuel: &mut Fuel) -> Result<Expr, SymError> {
    fuel.spend(1)?;
    let n = m.len();
    match n {
        0 => return Ok(Expr::int(1)),
        1 => return Ok(m[0][0].clone()),
        _ => {}
    }
    let mut terms = Vec::with_capacity(n);
    for j in 0..n {
        if m[0][j].is_zero() {
            continue;
        }
        let minor: Vec<Vec<Expr>> = m[1..]
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .filter(|(k, _)| *k != j)
                    .map(|(_, e)| e.clone())
                    .collect()
            })
            .collect();
        let c = det(&minor, fuel)?;
        let t = product(vec![m[0][j].clone(), c]);
        terms.push(if j % 2 == 0 { t } else { t.neg() });
    }
    let out = sum(terms);
    spend(fuel, &out)?;
    Ok(out)
}

/// Solve `a u = rhs` by Cramer's rule: `u_j = det(a_j) / det(a)`. Returns the solution and
/// `det(a)`; `None` when `det(a)` is canonically zero.
pub(crate) fn cramer(
    a: &[Vec<Expr>],
    rhs: &[Expr],
    fuel: &mut Fuel,
) -> Result<Option<(Vec<Expr>, Expr)>, SymError> {
    let da = det(a, fuel)?;
    if da.is_zero() {
        return Ok(None);
    }
    let inv = da.powi(-1);
    let mut out = Vec::with_capacity(rhs.len());
    for j in 0..rhs.len() {
        let aj: Vec<Vec<Expr>> = a
            .iter()
            .zip(rhs)
            .map(|(row, r)| {
                let mut row = row.clone();
                row[j] = r.clone();
                row
            })
            .collect();
        let dj = det(&aj, fuel)?;
        let u = dj.mul(&inv);
        spend(fuel, &u)?;
        out.push(u);
    }
    Ok(Some((out, da)))
}

/// The box axis of a symbol: the axis whose site is the symbol's label (`theta`, `theta'`).
pub(crate) fn axis_of<'a>(
    over: &'a SourceBox,
    s: &Sym,
) -> Option<&'a (
    regolith_uncertain::SourceId,
    regolith_num::Interval<regolith_num::Exact>,
)> {
    let label = s.label();
    over.axes().iter().find(|(id, _)| id.site() == label)
}

/// The Legendre transform of a Lagrangian quadratic in the velocities: `p = dL/dqdot`,
/// `H = p . qdot - L` with `qdot = M^-1 (p - b)`. The momenta are named `p_<q>`.
///
/// # Errors
/// `SymError::Unproved("singular_hessian")` when `det(d2L/dqdot2)` is not proved non-zero over
/// `over` (a symbol of it outside the box counts as unproved); `SymError::Shape` when `L` is not
/// quadratic in `qdot` (the 0.1 subset); `SymError::Fuel`.
pub fn legendre(l: &Lagrangian, over: &SourceBox, fuel: Fuel) -> Result<Hamiltonian, SymError> {
    let mut fuel = fuel;
    let n = l.q.len();
    if l.qdot.len() != n {
        return Err(SymError::Shape("legendre: q and qdot lengths".into()));
    }
    let grad: Vec<Expr> = l.qdot.iter().map(|v| d(&l.l, v)).collect();
    let mut m = vec![Vec::with_capacity(n); n];
    for i in 0..n {
        for j in 0..n {
            let mij = d(&grad[i], &l.qdot[j]);
            spend(&mut fuel, &mij)?;
            if l.qdot.iter().any(|v| mij.has(v)) {
                return Err(SymError::Shape("legendre: L not quadratic in qdot".into()));
            }
            m[i].push(mij);
        }
    }
    let dm = det(&m, &mut fuel)?;
    let mut env = Vec::new();
    for s in dm.symbols() {
        let Some((id, iv)) = axis_of(over, &s) else {
            return Err(SymError::Unproved("singular_hessian"));
        };
        env.push((s, Band::<()>::authored(id.clone(), iv, one())));
    }
    let w = eval_band(&dm, &env, &mut fuel)
        .map_err(|e| match e {
            SymError::Fuel { .. } => e,
            _ => SymError::Unproved("singular_hessian"),
        })?
        .wc();
    let zero = regolith_num::Exact::zero();
    if w.contains(&zero) {
        return Err(SymError::Unproved("singular_hessian"));
    }
    let at_rest: Vec<(Sym, Expr)> = l.qdot.iter().map(|v| (v.clone(), Expr::int(0))).collect();
    let p: Vec<Sym> = l.q.iter().map(Sym::momentum_of).collect();
    let rhs: Vec<Expr> = (0..n)
        .map(|i| Expr::var(&p[i]).sub(&subst(&grad[i], &at_rest)))
        .collect();
    let Some((v, _)) = cramer(&m, &rhs, &mut fuel)? else {
        return Err(SymError::Unproved("singular_hessian"));
    };
    let back: Vec<(Sym, Expr)> = l.qdot.iter().cloned().zip(v.iter().cloned()).collect();
    let pv = sum(p
        .iter()
        .zip(&v)
        .map(|(pi, vi)| Expr::var(pi).mul(vi))
        .collect());
    let h = pv.sub(&subst(&l.l, &back));
    spend(&mut fuel, &h)?;
    Ok(Hamiltonian {
        h,
        q: l.q.clone(),
        p,
        t: l.t.clone(),
    })
}

/// Reduce to `x_dot = f(x)`: the derivative of a state whose `dot()` is itself a state is that
/// state; the other derivatives are solved from `eqs`, which must be linear in them with a
/// mass matrix that is not identically singular. The solution carries `det != 0` as a guard,
/// and the side conditions of the `cancel` applied to each solved row.
///
/// # Errors
/// `R26339 dynamics_algebraic_loop` (`SymError::AlgebraicLoop`) when an equation holds no
/// unknown derivative (an algebraic constraint: a DAE), an unknown enters non-linearly (an
/// implicit loop), the mass matrix is canonically singular, or the counts differ.
pub fn to_first_order(eqs: &[Eq], state: &[Sym]) -> Result<OdeSystem, SymError> {
    let mut fuel = Fuel::unlimited();
    let mut unknowns: Vec<Sym> = Vec::new();
    for s in state {
        let sd = s.dot();
        if !state.iter().any(|x| x.same(&sd)) {
            unknowns.push(sd);
        }
    }
    let res: Vec<Expr> = eqs.iter().map(Eq::residual).collect();
    if res.len() != unknowns.len() {
        return Err(SymError::AlgebraicLoop(format!(
            "{} equations for {} unknown derivatives",
            res.len(),
            unknowns.len()
        )));
    }
    let mut a = Vec::with_capacity(res.len());
    let mut c = Vec::with_capacity(res.len());
    let zero: Vec<(Sym, Expr)> = unknowns.iter().map(|u| (u.clone(), Expr::int(0))).collect();
    for (k, r) in res.iter().enumerate() {
        if !unknowns.iter().any(|u| r.has(u)) {
            return Err(SymError::AlgebraicLoop(format!(
                "equation {k} holds no derivative of the state"
            )));
        }
        let mut row = Vec::with_capacity(unknowns.len());
        for u in &unknowns {
            let coef = d(r, u);
            if unknowns.iter().any(|w| coef.has(w)) {
                return Err(SymError::AlgebraicLoop(format!(
                    "equation {k} is not linear in {}",
                    u.label()
                )));
            }
            row.push(coef);
        }
        a.push(row);
        c.push(subst(r, &zero).neg());
    }
    let Some((sol, da)) = cramer(&a, &c, &mut fuel)? else {
        return Err(SymError::AlgebraicLoop(
            "the mass matrix is singular".into(),
        ));
    };
    let mut guards = Vec::new();
    if da.as_num().is_none() {
        guards.push(Condition::NonZero(da));
    }
    let mut f = Vec::with_capacity(state.len());
    for s in state {
        let sd = s.dot();
        if let Some(x) = state.iter().find(|x| x.same(&sd)) {
            f.push(Expr::var(x));
        } else {
            let k = unknowns.iter().position(|u| u.same(&sd)).unwrap_or(0);
            let g = cancel(&sol[k]);
            guards.extend(g.conditions);
            f.push(g.value);
        }
    }
    Ok(OdeSystem {
        state: state.to_vec(),
        input: Vec::new(),
        f,
        output: state.iter().map(|s| (s.clone(), Expr::var(s))).collect(),
        guards,
    })
}
