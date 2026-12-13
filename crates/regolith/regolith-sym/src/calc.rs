//! Exact differentiation, substitution and the guarded cancellation (lithos 4.9 `sym`).

use std::cmp::Ordering;

use crate::expr::{Expr, Func, Node, Ratio, Sym, cmp_expr, fun, power, product, rebuild, sum};

/// A side condition a guarded rewrite returns; it is never dropped silently.
#[derive(Clone, Debug)]
pub enum Condition {
    /// The expression is non-zero wherever the rewritten form is used.
    NonZero(Expr),
}

/// A rewritten value with the side conditions under which it equals its input.
#[derive(Clone, Debug)]
pub struct Guarded<T> {
    /// The rewritten value.
    pub value: T,
    /// The side conditions, sorted, once each; empty when the rewrite is unconditional.
    pub conditions: Vec<Condition>,
}

/// The canonical form of `e`: a rebuild through the canonical constructors (idempotent).
pub fn canonical(e: &Expr) -> Expr {
    rebuild(e)
}

/// Whether `a` and `b` have the same canonical tree.
pub fn same_tree(a: &Expr, b: &Expr) -> bool {
    cmp_expr(&canonical(a), &canonical(b)) == Ordering::Equal
}

/// The exact partial derivative `de/dx` (the trusted derivative rule set, lithos 4.9).
pub fn d(e: &Expr, x: &Sym) -> Expr {
    if !e.has(x) {
        return Expr::int(0);
    }
    match e.node() {
        Node::Num(_) => Expr::int(0),
        Node::Var(v) => Expr::int(i64::from(v.same(x))),
        Node::Add(ts) => sum(ts.iter().map(|t| d(t, x)).collect()),
        Node::Mul(fs) => {
            let mut terms = Vec::new();
            for i in 0..fs.len() {
                let di = d(&fs[i], x);
                if di.is_zero() {
                    continue;
                }
                let mut p: Vec<Expr> = fs
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, f)| f.clone())
                    .collect();
                p.push(di);
                terms.push(product(p));
            }
            sum(terms)
        }
        Node::Pow(b, r) => {
            let db = d(b, x);
            let lower = r
                .minus_one()
                .map_or_else(|| product(vec![power(b, *r), b.powi(-1)]), |m| power(b, m));
            product(vec![Expr::num(r.exact()), lower, db])
        }
        Node::Fun(f, a) => {
            let da = d(a, x);
            let outer = match f {
                Func::Sin => a.cos(),
                Func::Cos => a.sin().neg(),
                Func::Exp => e.clone(),
                Func::Ln => a.powi(-1),
                Func::Atan => Expr::int(1).add(&a.powi(2)).powi(-1),
            };
            outer.mul(&da)
        }
    }
}

/// Simultaneous substitution of every symbol of `m` by its expression, canonical.
pub fn subst(e: &Expr, m: &[(Sym, Expr)]) -> Expr {
    if m.is_empty() {
        return e.clone();
    }
    match e.node() {
        Node::Num(_) => e.clone(),
        Node::Var(v) => m
            .iter()
            .find(|(s, _)| s.same(v))
            .map_or_else(|| e.clone(), |(_, r)| r.clone()),
        Node::Add(ts) => sum(ts.iter().map(|t| subst(t, m)).collect()),
        Node::Mul(ts) => product(ts.iter().map(|t| subst(t, m)).collect()),
        Node::Pow(b, r) => power(&subst(b, m), *r),
        Node::Fun(f, a) => fun(*f, &subst(a, m)),
    }
}

/// Cancel integer powers of one base across signs (`x^a * x^-b`), returning `base != 0` for
/// every base a cancellation touched; never silent (lithos 4.9).
pub fn cancel(e: &Expr) -> Guarded<Expr> {
    let mut conds: Vec<Expr> = Vec::new();
    let value = cancel_in(e, &mut conds);
    conds.sort_by(cmp_expr);
    conds.dedup_by(|a, b| cmp_expr(a, b) == Ordering::Equal);
    Guarded {
        value,
        conditions: conds.into_iter().map(Condition::NonZero).collect(),
    }
}

fn cancel_in(e: &Expr, conds: &mut Vec<Expr>) -> Expr {
    match e.node() {
        Node::Num(_) | Node::Var(_) => e.clone(),
        Node::Add(ts) => sum(ts.iter().map(|t| cancel_in(t, conds)).collect()),
        Node::Pow(b, r) => power(&cancel_in(b, conds), *r),
        Node::Fun(f, a) => fun(*f, &cancel_in(a, conds)),
        Node::Mul(fs) => {
            let fs: Vec<Expr> = fs.iter().map(|f| cancel_in(f, conds)).collect();
            let mut bases: Vec<(Expr, Ratio)> = Vec::new();
            let mut rest: Vec<Expr> = Vec::new();
            for f in fs {
                let (b, r) = match f.node() {
                    Node::Pow(b, r) if r.is_int() => (b.clone(), *r),
                    Node::Num(_) => {
                        rest.push(f.clone());
                        continue;
                    }
                    _ => (f.clone(), Ratio::int(1)),
                };
                if let Some(slot) = bases
                    .iter_mut()
                    .find(|(x, _)| cmp_expr(x, &b) == Ordering::Equal)
                {
                    if (slot.1.num() < 0) != (r.num() < 0) {
                        conds.push(b.clone());
                    }
                    match slot.1.add(r) {
                        Some(s) => slot.1 = s,
                        None => rest.push(f.clone()),
                    }
                } else {
                    bases.push((b, r));
                }
            }
            for (b, r) in bases {
                rest.push(power(&b, r));
            }
            product(rest)
        }
    }
}
