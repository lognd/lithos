//! Expression trees in canonical form over the rationals (lithos 4.9 `sym`).
//!
//! Every constructor returns a canonical tree, so `canonical` is a rebuild and `same_tree` is a
//! structural comparison. The canonical rules are unique and bounded: flatten `+` and `*`, fold
//! numbers, collect like terms, collect integer powers of one base of one sign, sort children.
//! No rule divides: `x * x^-1` stays two factors until `cancel` (which returns `x != 0`).

use std::cmp::Ordering;
use std::fmt;
use std::sync::Arc;

use regolith_num::Exact;
use regolith_units::Unit;

/// A symbol: a name, its unit, and its time-derivative order (`q.dot()` has order 1 and the unit
/// of `q` per second). The unit is carried on every symbol (lithos 4.10 IC-SYM).
#[derive(Clone, Debug)]
pub struct Sym {
    name: String,
    unit: Unit,
    order: u8,
    conj: bool,
}

impl Sym {
    /// The symbol `name` in `unit`.
    pub fn new(name: &str, unit: Unit) -> Sym {
        Sym {
            name: name.to_owned(),
            unit,
            order: 0,
            conj: false,
        }
    }

    /// The momentum conjugate to `q`, named `p_<q>`. Its unit is that of the Lagrangian times
    /// seconds per unit of `q`; an `Expr` carries no unit of its own, so [`Sym::unit`] holds
    /// the unit of `q` and [`Sym::is_momentum`] marks the conversion.
    pub fn momentum_of(q: &Sym) -> Sym {
        Sym {
            name: format!("p_{}", q.label()),
            unit: q.unit.clone(),
            order: 0,
            conj: true,
        }
    }

    /// Whether this is a conjugate momentum made by [`Sym::momentum_of`].
    pub fn is_momentum(&self) -> bool {
        self.conj
    }

    /// The name, without the derivative order.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The unit of the underived symbol; the unit of `self` is that per second^`time_order`.
    pub fn unit(&self) -> &Unit {
        &self.unit
    }

    /// The time-derivative order.
    pub fn time_order(&self) -> u8 {
        self.order
    }

    /// The time derivative of this symbol (order + 1, saturating at 255).
    #[must_use]
    pub fn dot(&self) -> Sym {
        Sym {
            name: self.name.clone(),
            unit: self.unit.clone(),
            order: self.order.saturating_add(1),
            conj: self.conj,
        }
    }

    /// The display name: `name` followed by one `'` per derivative order.
    pub fn label(&self) -> String {
        let mut s = self.name.clone();
        for _ in 0..self.order {
            s.push('\'');
        }
        s
    }

    /// Identity: name, order and unit spelling.
    pub fn same(&self, o: &Sym) -> bool {
        cmp_sym(self, o) == Ordering::Equal
    }
}

pub(crate) fn cmp_sym(a: &Sym, b: &Sym) -> Ordering {
    a.name
        .cmp(&b.name)
        .then(a.order.cmp(&b.order))
        .then(a.conj.cmp(&b.conj))
        .then_with(|| a.unit.symbol().cmp(b.unit.symbol()))
}

/// An elementary function of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Func {
    /// `sin`.
    Sin,
    /// `cos`.
    Cos,
    /// `exp`.
    Exp,
    /// `ln`.
    Ln,
    /// `atan`.
    Atan,
}

impl Func {
    fn name(self) -> &'static str {
        match self {
            Func::Sin => "sin",
            Func::Cos => "cos",
            Func::Exp => "exp",
            Func::Ln => "ln",
            Func::Atan => "atan",
        }
    }
}

/// A rational exponent `p/q`, lowest terms, `q > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio {
    p: i32,
    q: u32,
}

fn gcd(a: u64, b: u64) -> u64 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Ratio {
    /// `p/q` in lowest terms; `None` for `q == 0` or an overflow.
    pub fn new(p: i64, q: i64) -> Option<Ratio> {
        if q == 0 {
            return None;
        }
        let g = i64::try_from(gcd(p.unsigned_abs(), q.unsigned_abs())).ok()?;
        let g = g.max(1);
        let s = if q < 0 { -1 } else { 1 };
        Some(Ratio {
            p: i32::try_from(s * p / g).ok()?,
            q: u32::try_from(s * q / g).ok()?,
        })
    }

    /// The integer `n`.
    pub fn int(n: i32) -> Ratio {
        Ratio { p: n, q: 1 }
    }

    /// Numerator.
    pub fn num(self) -> i32 {
        self.p
    }

    /// Denominator.
    pub fn den(self) -> u32 {
        self.q
    }

    pub(crate) fn is_int(self) -> bool {
        self.q == 1
    }

    pub(crate) fn add(self, o: Ratio) -> Option<Ratio> {
        Ratio::new(
            i64::from(self.p) * i64::from(o.q) + i64::from(o.p) * i64::from(self.q),
            i64::from(self.q) * i64::from(o.q),
        )
    }

    pub(crate) fn mul(self, o: Ratio) -> Option<Ratio> {
        Ratio::new(
            i64::from(self.p) * i64::from(o.p),
            i64::from(self.q) * i64::from(o.q),
        )
    }

    fn cmp(self, o: Ratio) -> Ordering {
        (i64::from(self.p) * i64::from(o.q)).cmp(&(i64::from(o.p) * i64::from(self.q)))
    }

    /// `self - 1`.
    pub(crate) fn minus_one(self) -> Option<Ratio> {
        self.add(Ratio::int(-1))
    }

    /// As an exact rational.
    pub(crate) fn exact(self) -> Exact {
        Exact::ratio(i64::from(self.p), i64::from(self.q)).unwrap_or_else(|_| Exact::zero())
    }
}

/// A node of the tree; read through [`Expr::node`].
#[derive(Debug)]
#[allow(clippy::large_enum_variant)] // nodes live behind an `Arc`; boxing a leaf buys nothing
pub enum Node {
    /// An exact number.
    Num(Exact),
    /// A symbol.
    Var(Sym),
    /// A sum of at least two terms, sorted.
    Add(Vec<Expr>),
    /// A product of at least two factors, sorted, the number first.
    Mul(Vec<Expr>),
    /// `base ^ exponent`, the exponent not `0` or `1`.
    Pow(Expr, Ratio),
    /// An elementary function.
    Fun(Func, Expr),
}

/// An expression: a shared canonical tree. It implements no `==`: [`crate::same_tree`] and
/// [`crate::canonical`] are the only equalities (lithos 4.10 IC-SYM).
#[derive(Clone)]
pub struct Expr(Arc<Node>);

impl fmt::Debug for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node() {
            Node::Num(x) => write!(f, "{}", x.to_canonical()),
            Node::Var(s) => write!(f, "{}", s.label()),
            Node::Add(ts) => {
                write!(f, "(")?;
                for (i, t) in ts.iter().enumerate() {
                    if i > 0 {
                        write!(f, " + ")?;
                    }
                    write!(f, "{t}")?;
                }
                write!(f, ")")
            }
            Node::Mul(ts) => {
                for (i, t) in ts.iter().enumerate() {
                    if i > 0 {
                        write!(f, "*")?;
                    }
                    write!(f, "{t}")?;
                }
                Ok(())
            }
            Node::Pow(b, e) => {
                if e.q == 1 {
                    write!(f, "{b}^{}", e.p)
                } else {
                    write!(f, "{b}^({}/{})", e.p, e.q)
                }
            }
            Node::Fun(g, a) => write!(f, "{}({a})", g.name()),
        }
    }
}

fn rank(n: &Node) -> u8 {
    match n {
        Node::Num(_) => 0,
        Node::Var(_) => 1,
        Node::Pow(..) => 2,
        Node::Mul(_) => 3,
        Node::Add(_) => 4,
        Node::Fun(..) => 5,
    }
}

fn cmp_list(a: &[Expr], b: &[Expr]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        let c = cmp_expr(x, y);
        if c != Ordering::Equal {
            return c;
        }
    }
    a.len().cmp(&b.len())
}

/// The total structural order of canonical trees.
pub(crate) fn cmp_expr(a: &Expr, b: &Expr) -> Ordering {
    if Arc::ptr_eq(&a.0, &b.0) {
        return Ordering::Equal;
    }
    match (a.node(), b.node()) {
        (Node::Num(x), Node::Num(y)) => x.pi_pow().cmp(&y.pi_pow()).then_with(|| x.cmp(y)),
        (Node::Var(x), Node::Var(y)) => cmp_sym(x, y),
        (Node::Add(x), Node::Add(y)) | (Node::Mul(x), Node::Mul(y)) => cmp_list(x, y),
        (Node::Pow(b1, e1), Node::Pow(b2, e2)) => cmp_expr(b1, b2).then(e1.cmp(*e2)),
        (Node::Fun(f1, x), Node::Fun(f2, y)) => f1.cmp(f2).then_with(|| cmp_expr(x, y)),
        (x, y) => rank(x).cmp(&rank(y)),
    }
}

impl Expr {
    fn mk(n: Node) -> Expr {
        Expr(Arc::new(n))
    }

    /// The node.
    pub fn node(&self) -> &Node {
        &self.0
    }

    /// An exact number.
    pub fn num(x: Exact) -> Expr {
        Expr::mk(Node::Num(x))
    }

    /// The integer `n`.
    pub fn int(n: i64) -> Expr {
        Expr::num(Exact::from_int(n))
    }

    /// The rational `p/q` (`0` when `q == 0`: callers pass literals).
    pub fn ratio(p: i64, q: i64) -> Expr {
        Expr::num(Exact::ratio(p, q).unwrap_or_else(|_| Exact::zero()))
    }

    /// A symbol.
    pub fn var(s: &Sym) -> Expr {
        Expr::mk(Node::Var(s.clone()))
    }

    /// The number, when this is one.
    pub fn as_num(&self) -> Option<&Exact> {
        match self.node() {
            Node::Num(x) => Some(x),
            _ => None,
        }
    }

    /// Whether this is the number zero.
    pub fn is_zero(&self) -> bool {
        self.as_num().is_some_and(Exact::is_zero)
    }

    /// The number of nodes (shared subtrees counted at each use).
    pub fn size(&self) -> u64 {
        match self.node() {
            Node::Num(_) | Node::Var(_) => 1,
            Node::Add(ts) | Node::Mul(ts) => 1 + ts.iter().map(Expr::size).sum::<u64>(),
            Node::Pow(b, _) | Node::Fun(_, b) => 1 + b.size(),
        }
    }

    /// Whether `s` occurs in the tree.
    pub fn has(&self, s: &Sym) -> bool {
        match self.node() {
            Node::Num(_) => false,
            Node::Var(v) => v.same(s),
            Node::Add(ts) | Node::Mul(ts) => ts.iter().any(|t| t.has(s)),
            Node::Pow(b, _) | Node::Fun(_, b) => b.has(s),
        }
    }

    /// Every symbol of the tree, sorted, once each.
    pub fn symbols(&self) -> Vec<Sym> {
        let mut out = Vec::new();
        self.collect_syms(&mut out);
        out.sort_by(cmp_sym);
        out.dedup_by(|a, b| a.same(b));
        out
    }

    fn collect_syms(&self, out: &mut Vec<Sym>) {
        match self.node() {
            Node::Num(_) => {}
            Node::Var(v) => out.push(v.clone()),
            Node::Add(ts) | Node::Mul(ts) => ts.iter().for_each(|t| t.collect_syms(out)),
            Node::Pow(b, _) | Node::Fun(_, b) => b.collect_syms(out),
        }
    }

    /// `self + o`, canonical.
    #[must_use]
    pub fn add(&self, o: &Expr) -> Expr {
        sum(vec![self.clone(), o.clone()])
    }

    /// `self - o`, canonical.
    #[must_use]
    pub fn sub(&self, o: &Expr) -> Expr {
        sum(vec![self.clone(), o.neg()])
    }

    /// `-self`, canonical.
    #[must_use]
    pub fn neg(&self) -> Expr {
        product(vec![Expr::int(-1), self.clone()])
    }

    /// `self * o`, canonical.
    #[must_use]
    pub fn mul(&self, o: &Expr) -> Expr {
        product(vec![self.clone(), o.clone()])
    }

    /// `self * o^-1`, canonical; no factor cancels (see [`crate::cancel`]).
    #[must_use]
    pub fn div(&self, o: &Expr) -> Expr {
        product(vec![self.clone(), o.powi(-1)])
    }

    /// `self ^ n`.
    #[must_use]
    pub fn powi(&self, n: i32) -> Expr {
        power(self, Ratio::int(n))
    }

    /// `self ^ (p/q)`; `q == 0` gives `self` unchanged.
    #[must_use]
    pub fn powr(&self, p: i32, q: i32) -> Expr {
        match Ratio::new(i64::from(p), i64::from(q)) {
            Some(r) => power(self, r),
            None => self.clone(),
        }
    }

    /// `sqrt(self)` as `self^(1/2)`.
    #[must_use]
    pub fn sqrt(&self) -> Expr {
        self.powr(1, 2)
    }

    /// `f(self)`.
    #[must_use]
    pub fn apply(&self, f: Func) -> Expr {
        fun(f, self)
    }

    /// `sin(self)`.
    #[must_use]
    pub fn sin(&self) -> Expr {
        fun(Func::Sin, self)
    }

    /// `cos(self)`.
    #[must_use]
    pub fn cos(&self) -> Expr {
        fun(Func::Cos, self)
    }

    /// `exp(self)`.
    #[must_use]
    pub fn exp(&self) -> Expr {
        fun(Func::Exp, self)
    }

    /// `ln(self)`.
    #[must_use]
    pub fn ln(&self) -> Expr {
        fun(Func::Ln, self)
    }

    /// `atan(self)`.
    #[must_use]
    pub fn atan(&self) -> Expr {
        fun(Func::Atan, self)
    }
}

fn exact_mul(a: &Exact, b: &Exact) -> Option<Exact> {
    a.checked_mul(b).ok()
}

/// Split a term into `(coefficient, rest)`; `rest` is `None` for a number.
fn split_coef(t: &Expr) -> (Exact, Option<Expr>) {
    match t.node() {
        Node::Num(x) => (x.clone(), None),
        Node::Mul(fs) => match fs[0].node() {
            Node::Num(c) => {
                let rest: Vec<Expr> = fs[1..].to_vec();
                let r = if rest.len() == 1 {
                    rest[0].clone()
                } else {
                    Expr::mk(Node::Mul(rest))
                };
                (c.clone(), Some(r))
            }
            _ => (Exact::one(), Some(t.clone())),
        },
        _ => (Exact::one(), Some(t.clone())),
    }
}

/// The canonical sum of `terms`.
pub(crate) fn sum(terms: Vec<Expr>) -> Expr {
    let mut flat = Vec::new();
    for t in terms {
        match t.node() {
            Node::Add(ts) => flat.extend(ts.iter().cloned()),
            _ => flat.push(t),
        }
    }
    // (coefficient, rest): collect by rest and pi power of the coefficient
    let mut parts: Vec<(Exact, Option<Expr>)> = flat.iter().map(split_coef).collect();
    parts.sort_by(|a, b| {
        let k = match (&a.1, &b.1) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
            (Some(x), Some(y)) => cmp_expr(x, y),
        };
        k.then(a.0.pi_pow().cmp(&b.0.pi_pow()))
    });
    let mut merged: Vec<(Exact, Option<Expr>)> = Vec::new();
    for (c, r) in parts {
        if let Some((lc, lr)) = merged.last_mut() {
            let same_rest = match (&*lr, &r) {
                (None, None) => true,
                (Some(x), Some(y)) => cmp_expr(x, y) == Ordering::Equal,
                _ => false,
            };
            if same_rest
                && (lc.pi_pow() == c.pi_pow() || lc.is_zero() || c.is_zero())
                && let Ok(s) = lc.checked_add(&c)
            {
                *lc = s;
                continue;
            }
        }
        merged.push((c, r));
    }
    let mut out: Vec<Expr> = merged
        .into_iter()
        .filter(|(c, _)| !c.is_zero())
        .map(|(c, r)| match r {
            None => Expr::num(c),
            Some(r) => scale(&c, &r),
        })
        .collect();
    out.sort_by(cmp_expr);
    match out.len() {
        0 => Expr::int(0),
        1 => out.pop().unwrap_or_else(|| Expr::int(0)),
        _ => Expr::mk(Node::Add(out)),
    }
}

/// `c * r` where `r` carries no numeric factor.
fn scale(c: &Exact, r: &Expr) -> Expr {
    if *c == Exact::one() {
        return r.clone();
    }
    let mut fs = vec![Expr::num(c.clone())];
    match r.node() {
        Node::Mul(rs) => fs.extend(rs.iter().cloned()),
        _ => fs.push(r.clone()),
    }
    Expr::mk(Node::Mul(fs))
}

/// `(base, exponent)` of a factor; a non-integer power is its own base with exponent 1.
fn split_pow(f: &Expr) -> (Expr, Ratio) {
    match f.node() {
        Node::Pow(b, e) if e.is_int() => (b.clone(), *e),
        _ => (f.clone(), Ratio::int(1)),
    }
}

fn sign(e: Ratio) -> i8 {
    if e.p < 0 { -1 } else { 1 }
}

/// The canonical product of `factors`.
pub(crate) fn product(factors: Vec<Expr>) -> Expr {
    let mut flat = Vec::new();
    for f in factors {
        match f.node() {
            Node::Mul(fs) => flat.extend(fs.iter().cloned()),
            _ => flat.push(f),
        }
    }
    let mut coef = Exact::one();
    let mut extra_nums: Vec<Expr> = Vec::new();
    let mut pows: Vec<(Expr, Ratio)> = Vec::new();
    for f in flat {
        if let Node::Num(x) = f.node() {
            if x.is_zero() {
                return Expr::int(0);
            }
            match exact_mul(&coef, x) {
                Some(c) => coef = c,
                None => extra_nums.push(f.clone()),
            }
            continue;
        }
        pows.push(split_pow(&f));
    }
    // collect integer powers of one base and one sign (no cancellation across signs)
    pows.sort_by(|a, b| cmp_expr(&a.0, &b.0).then(sign(a.1).cmp(&sign(b.1))));
    let mut merged: Vec<(Expr, Ratio)> = Vec::new();
    for (b, e) in pows {
        if let Some((lb, le)) = merged.last_mut()
            && cmp_expr(lb, &b) == Ordering::Equal
            && sign(*le) == sign(e)
            && let Some(s) = le.add(e)
        {
            *le = s;
            continue;
        }
        merged.push((b, e));
    }
    let mut out: Vec<Expr> = Vec::new();
    for (b, e) in merged {
        let f = power(&b, e);
        match f.node() {
            Node::Num(x) => match exact_mul(&coef, x) {
                Some(c) => coef = c,
                None => extra_nums.push(f.clone()),
            },
            Node::Mul(fs) => out.extend(fs.iter().cloned()),
            _ => out.push(f),
        }
    }
    if coef.is_zero() {
        return Expr::int(0);
    }
    out.sort_by(cmp_expr);
    // a number times one sum distributes: `2*(x + y)` is `2*x + 2*y`
    if out.len() == 1
        && extra_nums.is_empty()
        && coef != Exact::one()
        && let Node::Add(ts) = out[0].node()
    {
        let c = Expr::num(coef);
        return sum(ts
            .iter()
            .map(|t| product(vec![c.clone(), t.clone()]))
            .collect());
    }
    extra_nums.sort_by(cmp_expr);
    let mut all = Vec::new();
    if coef != Exact::one() || (out.is_empty() && extra_nums.is_empty()) {
        all.push(Expr::num(coef));
    }
    all.extend(extra_nums);
    all.extend(out);
    if all.len() == 1 {
        return all.pop().unwrap_or_else(|| Expr::int(1));
    }
    Expr::mk(Node::Mul(all))
}

/// The canonical `b ^ e`.
pub(crate) fn power(b: &Expr, e: Ratio) -> Expr {
    if e.p == 0 {
        return Expr::int(1);
    }
    if e == Ratio::int(1) {
        return b.clone();
    }
    match b.node() {
        Node::Num(x) => {
            if let Ok(v) = x.checked_pow_ratio(e.p, e.q) {
                return Expr::num(v);
            }
            if x.is_zero() {
                // 0^negative: left as a tree; evaluation refuses it
                return Expr::mk(Node::Pow(b.clone(), e));
            }
        }
        Node::Pow(bb, e1) if e.is_int() => {
            if let Some(p) = e1.mul(e) {
                return power(bb, p);
            }
        }
        Node::Mul(fs) if e.is_int() => {
            return product(fs.iter().map(|f| power(f, e)).collect());
        }
        _ => {}
    }
    Expr::mk(Node::Pow(b.clone(), e))
}

/// The canonical `f(a)`; folds only the exact values `sin 0`, `cos 0`, `exp 0`, `ln 1`, `atan 0`.
pub(crate) fn fun(f: Func, a: &Expr) -> Expr {
    if let Some(x) = a.as_num() {
        let z = x.is_zero();
        match f {
            Func::Sin | Func::Atan if z => return Expr::int(0),
            Func::Cos | Func::Exp if z => return Expr::int(1),
            Func::Ln if *x == Exact::one() => return Expr::int(0),
            _ => {}
        }
    }
    Expr::mk(Node::Fun(f, a.clone()))
}

/// Rebuild bottom-up through the constructors.
pub(crate) fn rebuild(e: &Expr) -> Expr {
    match e.node() {
        Node::Num(_) | Node::Var(_) => e.clone(),
        Node::Add(ts) => sum(ts.iter().map(rebuild).collect()),
        Node::Mul(ts) => product(ts.iter().map(rebuild).collect()),
        Node::Pow(b, r) => power(&rebuild(b), *r),
        Node::Fun(f, a) => fun(*f, &rebuild(a)),
    }
}
