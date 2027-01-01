//! IC-SYM behaviour (lithos 4.9 `sym`, 4.10 IC-SYM), in contract order.

#![allow(clippy::many_single_char_names, clippy::similar_names)]

use regolith_num::{Exact, Interval};
use regolith_uncertain::{Band, SourceBox, SourceId};
use regolith_units::UnitTable;

use regolith_sym::{
    Condition, Eq, Expr, Fuel, Hamiltonian, Lagrangian, Point, Poly, SymError, ad_forward, cancel,
    canonical, d, euler_lagrange, eval_band, hamilton, legendre, linearize, root_of, same_tree,
    subst, to_first_order,
};

fn sym(name: &str, unit: &str) -> regolith_sym::Sym {
    let t = UnitTable::core().unwrap();
    regolith_sym::Sym::new(name, t.parse_unit(unit).unwrap())
}

/// The dimensionless unit `1`: `regolith-sym` evaluates over dimensionless bands.
fn one() -> regolith_units::Unit {
    UnitTable::core().unwrap().parse_unit("1").unwrap()
}

fn v(s: &regolith_sym::Sym) -> Expr {
    Expr::var(s)
}

fn q(p: i64, d: i64) -> Exact {
    Exact::ratio(p, d).unwrap()
}

fn same(a: &Expr, b: &Expr) {
    assert!(same_tree(a, b), "not the same tree:\n  {a}\n  {b}");
}

// -- canonical and same_tree --------------------------------------------------------------

#[test]
fn canonical_collects_like_terms_and_powers() {
    let x = v(&sym("x", "m"));
    let y = v(&sym("y", "m"));
    same(&x.add(&x), &Expr::int(2).mul(&x));
    same(&x.mul(&x), &x.powi(2));
    same(&x.sub(&x), &Expr::int(0));
    same(&x.add(&y), &y.add(&x));
    same(&x.mul(&y).mul(&x), &y.mul(&x.powi(2)));
    same(&x.mul(&Expr::int(0)), &Expr::int(0));
    same(
        &Expr::ratio(1, 2).add(&Expr::ratio(1, 3)),
        &Expr::ratio(5, 6),
    );
    same(&x.powi(2).powi(3), &x.powi(6));
    same(&x.mul(&y).powi(2), &x.powi(2).mul(&y.powi(2)));
    same(&Expr::int(0).sin(), &Expr::int(0));
    same(&Expr::int(0).cos(), &Expr::int(1));
    assert!(!same_tree(&x, &y));
    // canonical is idempotent
    let e = x.mul(&y).add(&x.sin()).powi(2);
    same(&canonical(&canonical(&e)), &e);
}

#[test]
fn canonical_never_divides_silently() {
    let x = v(&sym("x", "m"));
    let e = x.div(&x);
    assert!(!same_tree(&e, &Expr::int(1)), "x/x folded silently: {e}");
    let g = cancel(&e);
    same(&g.value, &Expr::int(1));
    assert_eq!(g.conditions.len(), 1);
    let Condition::NonZero(c) = &g.conditions[0];
    same(c, &x);
    // nothing to cancel: no condition
    assert!(cancel(&x.powi(2)).conditions.is_empty());
}

#[test]
fn pi_powers_stay_exact() {
    let x = v(&sym("x", "m"));
    let pi = Expr::num(Exact::pi(1));
    let e = pi.add(&Expr::int(1)).add(&pi);
    same(
        &e,
        &Expr::num(q(2, 1).checked_mul(&Exact::pi(1)).unwrap()).add(&Expr::int(1)),
    );
    same(&pi.mul(&x).add(&x), &x.add(&pi.mul(&x)));
}

// -- d and subst --------------------------------------------------------------------------

#[test]
fn derivative_rule_set() {
    let xs = sym("x", "m");
    let x = v(&xs);
    let y = v(&sym("y", "m"));
    same(&d(&x.powi(3), &xs), &Expr::int(3).mul(&x.powi(2)));
    same(&d(&x.sin(), &xs), &x.cos());
    same(&d(&x.cos(), &xs), &x.sin().neg());
    same(&d(&x.mul(&y), &xs), &y);
    same(&d(&y, &xs), &Expr::int(0));
    same(
        &d(&Expr::int(2).mul(&x).exp(), &xs),
        &Expr::int(2).mul(&Expr::int(2).mul(&x).exp()),
    );
    same(&d(&x.ln(), &xs), &x.powi(-1));
    same(&d(&x.atan(), &xs), &Expr::int(1).add(&x.powi(2)).powi(-1));
    same(&d(&x.sqrt(), &xs), &Expr::ratio(1, 2).mul(&x.powr(-1, 2)));
    same(&d(&x.powi(-1), &xs), &x.powi(-2).neg());
    // chain rule through a product inside sin
    same(&d(&x.mul(&y).sin(), &xs), &y.mul(&x.mul(&y).cos()));
    // the derivative of a time-derivative symbol is distinct
    assert!(!xs.same(&xs.dot()));
    same(&d(&v(&xs.dot()), &xs), &Expr::int(0));
}

#[test]
fn subst_is_simultaneous_and_canonical() {
    let xs = sym("x", "m");
    let ys = sym("y", "m");
    let e = v(&xs).add(&v(&ys).powi(2));
    let r = subst(&e, &[(xs.clone(), v(&ys)), (ys.clone(), v(&xs))]);
    same(&r, &v(&ys).add(&v(&xs).powi(2)));
    same(
        &subst(&e, &[(xs, Expr::int(1)), (ys, Expr::int(2))]),
        &Expr::int(5),
    );
}

// -- ad_forward ---------------------------------------------------------------------------

#[test]
fn ad_forward_exact_point() {
    let xs = sym("x", "m");
    let ys = sym("y", "m");
    let e = v(&xs).powi(2).mul(&v(&ys)).add(&v(&ys));
    let at = vec![
        (xs, Band::exact(Exact::from_int(3), &one())),
        (ys, Band::exact(Exact::from_int(2), &one())),
    ];
    let (val, g) = ad_forward(&e, &at).unwrap();
    assert_eq!(val.nominal(), Exact::from_int(20));
    assert_eq!(g[0].nominal(), Exact::from_int(12));
    assert_eq!(g[1].nominal(), Exact::from_int(10));
    // an unbound symbol is refused, not guessed
    let zs = sym("z", "m");
    assert!(matches!(
        ad_forward(&v(&zs), &at),
        Err(SymError::Unbound(_))
    ));
}

// -- Euler-Lagrange, Hamilton, Legendre ---------------------------------------------------

struct Pendulum {
    th: regolith_sym::Sym,
    m: Expr,
    l: Expr,
    g: Expr,
    lag: Lagrangian,
}

fn pendulum() -> Pendulum {
    let th = sym("th", "rad");
    let m = v(&sym("m", "kg"));
    let l = v(&sym("l", "m"));
    let g = v(&sym("g", "m/s^2"));
    let thd = th.dot();
    let kin = Expr::ratio(1, 2)
        .mul(&m)
        .mul(&l.powi(2))
        .mul(&v(&thd).powi(2));
    let pot = m.mul(&g).mul(&l).mul(&v(&th).cos());
    let lag = Lagrangian {
        l: kin.add(&pot),
        q: vec![th.clone()],
        qdot: vec![thd],
        t: sym("t", "s"),
        q_ext: vec![],
    };
    Pendulum { th, m, l, g, lag }
}

#[test]
fn euler_lagrange_pendulum() {
    let p = pendulum();
    let eqs = euler_lagrange(&p.lag, Fuel::new(10_000)).unwrap();
    assert_eq!(eqs.len(), 1);
    let thdd = v(&p.th.dot().dot());
    let want =
        p.m.mul(&p.l.powi(2))
            .mul(&thdd)
            .add(&p.m.mul(&p.g).mul(&p.l).mul(&v(&p.th).sin()));
    same(&eqs[0].residual(), &want);
}

#[test]
fn fuel_exceeded_is_r26340() {
    let p = pendulum();
    let e = euler_lagrange(&p.lag, Fuel::new(3)).unwrap_err();
    assert_eq!(e.code(), Some("R26340 sym_fuel_exceeded"));
    assert!(e.to_string().starts_with("R26340 sym_fuel_exceeded"));
    let h = Hamiltonian {
        h: v(&p.th).powi(2),
        q: vec![p.th.clone()],
        p: vec![regolith_sym::Sym::momentum_of(&p.th)],
        t: sym("t", "s"),
    };
    assert_eq!(
        hamilton(&h, Fuel::new(0)).unwrap_err().code(),
        Some("R26340 sym_fuel_exceeded")
    );
}

#[test]
fn hamilton_oscillator() {
    let xs = sym("x", "m");
    let ps = regolith_sym::Sym::momentum_of(&xs);
    let m = v(&sym("m", "kg"));
    let k = v(&sym("k", "N/m"));
    let h = Expr::ratio(1, 2)
        .mul(&v(&ps).powi(2))
        .div(&m)
        .add(&Expr::ratio(1, 2).mul(&k).mul(&v(&xs).powi(2)));
    let eqs = hamilton(
        &Hamiltonian {
            h,
            q: vec![xs.clone()],
            p: vec![ps.clone()],
            t: sym("t", "s"),
        },
        Fuel::new(1000),
    )
    .unwrap();
    same(&eqs[0].lhs, &v(&xs.dot()));
    same(&eqs[0].rhs, &v(&ps).div(&m));
    same(&eqs[1].lhs, &v(&ps.dot()));
    same(&eqs[1].rhs, &k.mul(&v(&xs)).neg());
}

fn axis(name: &str, lo: Exact, hi: Exact) -> (SourceId, Interval<Exact>) {
    (SourceId::new("top", name), Interval::new(lo, hi).unwrap())
}

#[test]
fn legendre_oscillator_and_singular_hessian() {
    let xs = sym("x", "m");
    let ms = sym("m", "kg");
    let (m, k) = (v(&ms), v(&sym("k", "N/m")));
    let xd = xs.dot();
    let lag = Lagrangian {
        l: Expr::ratio(1, 2)
            .mul(&m)
            .mul(&v(&xd).powi(2))
            .sub(&Expr::ratio(1, 2).mul(&k).mul(&v(&xs).powi(2))),
        q: vec![xs.clone()],
        qdot: vec![xd],
        t: sym("t", "s"),
        q_ext: vec![],
    };
    let over = SourceBox::new(vec![axis("m", q(1, 1), q(2, 1))]);
    let h = legendre(&lag, &over, Fuel::new(10_000)).unwrap();
    let p = v(&h.p[0]);
    let want = Expr::ratio(1, 2)
        .mul(&p.powi(2))
        .div(&m)
        .add(&Expr::ratio(1, 2).mul(&k).mul(&v(&xs).powi(2)));
    same(&cancel(&h.h).value, &want);
    // the Hessian m may be zero over this box
    let over0 = SourceBox::new(vec![axis("m", q(-1, 1), q(1, 1))]);
    assert!(matches!(
        legendre(&lag, &over0, Fuel::new(10_000)),
        Err(SymError::Unproved("singular_hessian"))
    ));
    // m outside the box: not proved
    assert!(matches!(
        legendre(&lag, &SourceBox::new(vec![]), Fuel::new(10_000)),
        Err(SymError::Unproved("singular_hessian"))
    ));
}

// -- to_first_order -----------------------------------------------------------------------

#[test]
fn first_order_pendulum_guarded() {
    let p = pendulum();
    let eqs = euler_lagrange(&p.lag, Fuel::new(10_000)).unwrap();
    let thd = p.th.dot();
    let ode = to_first_order(&eqs, &[p.th.clone(), thd.clone()]).unwrap();
    same(&ode.f[0], &v(&thd));
    let want = p.g.mul(&v(&p.th).sin()).div(&p.l).neg();
    same(&ode.f[1], &want);
    // det(m l^2) != 0 and the cancelled bases m, l != 0 are carried, never dropped
    assert!(ode.guards.len() >= 2, "guards: {:?}", ode.guards);
    assert!(
        ode.guards
            .iter()
            .any(|Condition::NonZero(c)| same_tree(c, &p.l))
    );
}

#[test]
fn algebraic_loop_is_r26339() {
    let xs = sym("x", "m");
    let ys = sym("y", "m");
    // x' = y with y = x: the second equation holds no derivative (a DAE)
    let eqs = vec![
        Eq {
            lhs: v(&xs.dot()),
            rhs: v(&ys),
        },
        Eq {
            lhs: v(&ys),
            rhs: v(&xs),
        },
    ];
    let e = to_first_order(&eqs, std::slice::from_ref(&xs)).unwrap_err();
    assert_eq!(e.code(), Some("R26339 dynamics_algebraic_loop"));
    // implicit in the derivative
    let eqs = vec![Eq {
        lhs: v(&xs.dot()).powi(2),
        rhs: v(&xs),
    }];
    let e = to_first_order(&eqs, std::slice::from_ref(&xs)).unwrap_err();
    assert_eq!(e.code(), Some("R26339 dynamics_algebraic_loop"));
    // a singular mass matrix: x' + y' = 0 twice
    let s = v(&xs.dot()).add(&v(&ys.dot()));
    let eqs = vec![
        Eq {
            lhs: s.clone(),
            rhs: Expr::int(0),
        },
        Eq {
            lhs: s,
            rhs: Expr::int(1),
        },
    ];
    let e = to_first_order(&eqs, &[xs, ys]).unwrap_err();
    assert_eq!(e.code(), Some("R26339 dynamics_algebraic_loop"));
}

// -- linearize and the residual containment property --------------------------------------

/// Seeded points per corpus system: T12 asks for 1000, run under `--release`; a debug build
/// samples 50 (the bignum band engine is slow unoptimised). `SYM_POINTS` overrides.
const POINTS_DEFAULT: usize = if cfg!(debug_assertions) { 50 } else { 1000 };
#[allow(non_snake_case)]
fn POINTS_get() -> usize {
    std::env::var("SYM_POINTS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(POINTS_DEFAULT)
}

struct Lcg(u64);
impl Lcg {
    fn pick(&mut self, iv: &Interval<Exact>) -> Exact {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let k = i64::try_from((self.0 >> 33) % 2001).unwrap();
        let w = iv.hi().checked_sub(iv.lo()).unwrap();
        iv.lo()
            .checked_add(&w.checked_mul(&q(k, 2000)).unwrap())
            .unwrap()
    }
}

/// For `n` seeded points of the box, the enclosure of `f(z) - f(z0) - J (z - z0)` at the point
/// meets the returned residual and holds its own midpoint inside it.
fn containment(ode: &regolith_sym::OdeSystem, at: &Point, over: &SourceBox, split: u32, n: usize) {
    let lin = linearize(ode, at, over, split, Fuel::new(50_000_000)).unwrap();
    assert!(lin.conservative);
    let z: Vec<_> = ode.state.iter().chain(&ode.input).cloned().collect();
    let mut rng = Lcg(0x5eed);
    let val = |s: &regolith_sym::Sym| at.values.iter().find(|(x, _)| x.same(s)).unwrap().1.clone();
    let env0: Vec<_> = at
        .values
        .iter()
        .map(|(s, e)| (s.clone(), Band::exact(e.clone(), &one())))
        .collect();
    // f(z0) and J(z0), once: the exact partials, not the returned bands
    let mut fuel = Fuel::new(u64::MAX);
    let f0: Vec<_> = ode
        .f
        .iter()
        .map(|fi| eval_band(fi, &env0, &mut fuel).unwrap())
        .collect();
    let j0: Vec<Vec<_>> = ode
        .f
        .iter()
        .map(|fi| {
            z.iter()
                .map(|s| eval_band(&d(fi, s), &env0, &mut fuel).unwrap())
                .collect()
        })
        .collect();
    for _ in 0..n {
        let envz: Vec<_> = at
            .values
            .iter()
            .map(|(s, e)| {
                let x = over
                    .axes()
                    .iter()
                    .find(|(id, _)| id.site() == s.label())
                    .map_or_else(|| e.clone(), |(_, iv)| rng.pick(iv));
                (s.clone(), Band::exact(x, &one()))
            })
            .collect();
        for (i, fi) in ode.f.iter().enumerate() {
            let mut r = eval_band(fi, &envz, &mut fuel)
                .unwrap()
                .sub(&f0[i])
                .unwrap();
            for (j, s) in z.iter().enumerate() {
                let k = envz.iter().position(|(x, _)| x.same(s)).unwrap();
                let dz = envz[k].1.sub(&Band::exact(val(s), &one())).unwrap();
                r = r.sub(&j0[i][j].mul::<(), ()>(&dz).unwrap()).unwrap();
            }
            let w = r.wc();
            let res = &lin.residual[i];
            assert!(
                w.overlaps(res),
                "row {i}: sample {w:?} outside residual {res:?}"
            );
            assert!(
                res.contains(&r.nominal()),
                "row {i}: {:?} outside {res:?}",
                r.nominal()
            );
        }
    }
}

#[test]
fn linearize_pendulum() {
    let p = pendulum();
    let eqs = euler_lagrange(&p.lag, Fuel::new(10_000)).unwrap();
    let thd = p.th.dot();
    let ode = to_first_order(&eqs, &[p.th.clone(), thd.clone()]).unwrap();
    let at = Point {
        values: vec![
            (p.th.clone(), Exact::zero()),
            (thd.clone(), Exact::zero()),
            (sym("m", "kg"), q(1, 1)),
            (sym("l", "m"), q(1, 2)),
            (sym("g", "m/s^2"), q(981, 100)),
        ],
    };
    let over = SourceBox::new(vec![
        axis("th", q(-1, 10), q(1, 10)),
        axis("th'", q(-1, 10), q(1, 10)),
    ]);
    let lin = linearize(&ode, &at, &over, 4, Fuel::new(1_000_000)).unwrap();
    // A = [[0, 1], [-g/l, 0]]
    assert_eq!(lin.a.get(0, 1).unwrap().nominal(), Exact::one());
    assert!(lin.a.get(1, 0).unwrap().wc().contains(&q(-981, 50)));
    assert!(lin.equilibrium.iter().all(|e| e.contains(&Exact::zero())));
    assert_eq!(lin.c.rows, 2);
    assert!(lin.a.row_syms[1].same(&thd.dot()));
    // the residual of the linear row is zero, the sin row is not
    assert!(lin.residual[0].contains(&Exact::zero()));
    containment(&ode, &at, &over, 4, POINTS_get());
    // the same work under too little fuel
    let e = linearize(&ode, &at, &over, 4, Fuel::new(50)).unwrap_err();
    assert_eq!(e.code(), Some("R26340 sym_fuel_exceeded"));
}

#[test]
fn linearize_cart_pole() {
    let xs = sym("x", "m");
    let th = sym("th", "rad");
    let (xd, thd) = (xs.dot(), th.dot());
    let (ms, mm, ls, gs, fs) = (
        sym("M", "kg"),
        sym("mp", "kg"),
        sym("l", "m"),
        sym("g", "m/s^2"),
        sym("F", "N"),
    );
    let (bm, m, l, g) = (v(&ms), v(&mm), v(&ls), v(&gs));
    let half = Expr::ratio(1, 2);
    let lag = half
        .mul(&bm.add(&m))
        .mul(&v(&xd).powi(2))
        .add(&m.mul(&l).mul(&v(&xd)).mul(&v(&thd)).mul(&v(&th).cos()))
        .add(&half.mul(&m).mul(&l.powi(2)).mul(&v(&thd).powi(2)))
        .sub(&m.mul(&g).mul(&l).mul(&v(&th).cos()));
    let lag = Lagrangian {
        l: lag,
        q: vec![xs.clone(), th.clone()],
        qdot: vec![xd.clone(), thd.clone()],
        t: sym("t", "s"),
        q_ext: vec![v(&fs)],
    };
    let eqs = euler_lagrange(&lag, Fuel::new(100_000)).unwrap();
    let mut ode = to_first_order(&eqs, &[xs.clone(), th.clone(), xd.clone(), thd.clone()]).unwrap();
    ode.input = vec![fs.clone()];
    let at = Point {
        values: vec![
            (xs, Exact::zero()),
            (th, Exact::zero()),
            (xd, Exact::zero()),
            (thd, Exact::zero()),
            (fs, Exact::zero()),
            (ms, q(1, 1)),
            (mm, q(1, 10)),
            (ls, q(1, 2)),
            (gs, q(981, 100)),
        ],
    };
    let over = SourceBox::new(vec![
        axis("th", q(-1, 20), q(1, 20)),
        axis("th'", q(-1, 20), q(1, 20)),
        axis("x'", q(-1, 10), q(1, 10)),
        axis("F", q(-1, 1), q(1, 1)),
    ]);
    let lin = linearize(&ode, &at, &over, 2, Fuel::new(50_000_000)).unwrap();
    // xdd = -mp g / M th + F / M ; thdd = (M + mp) g / (M l) th - F / (M l)
    assert!(lin.a.get(2, 1).unwrap().wc().contains(&q(-981, 1000)));
    assert!(lin.a.get(3, 1).unwrap().wc().contains(&q(21_582, 1000)));
    assert!(lin.b.get(2, 0).unwrap().wc().contains(&q(1, 1)));
    assert!(lin.b.get(3, 0).unwrap().wc().contains(&q(-2, 1)));
    containment(&ode, &at, &over, 2, POINTS_get());
}

#[test]
fn linearize_parameter_band_and_unbound() {
    // x' = -k x with k over a box: A is a band over k
    let xs = sym("x", "m");
    let ks = sym("k", "1/s");
    let ode = regolith_sym::OdeSystem {
        state: vec![xs.clone()],
        input: vec![],
        f: vec![v(&ks).mul(&v(&xs)).neg()],
        output: vec![(xs.clone(), v(&xs))],
        guards: vec![],
    };
    let at = Point {
        values: vec![(xs.clone(), Exact::zero())],
    };
    let over = SourceBox::new(vec![
        axis("k", q(1, 1), q(3, 1)),
        axis("x", q(-1, 1), q(1, 1)),
    ]);
    let lin = linearize(&ode, &at, &over, 1, Fuel::new(100_000)).unwrap();
    let a = lin.a.get(0, 0).unwrap().wc();
    assert_eq!((a.lo(), a.hi()), (&q(-3, 1), &q(-1, 1)));
    // linear in x for every k: the residual holds zero (the band product of k and x is
    // nonlinear in the sources, so the enclosure is not the point zero)
    assert!(lin.residual[0].contains(&Exact::zero()));
    let e = linearize(&ode, &at, &SourceBox::new(vec![]), 1, Fuel::new(100_000)).unwrap_err();
    assert!(matches!(e, SymError::Unbound(ref s) if s == "k"));
}

// -- root_of ------------------------------------------------------------------------------

#[test]
fn root_of_is_a_value() {
    let p = Poly {
        coeffs: vec![q(-2, 1), Exact::zero(), Exact::one(), Exact::zero()],
    };
    let r = root_of(&p, 1);
    assert_eq!(r.index(), 1);
    assert_eq!(r.poly().coeffs.len(), 3);
}

// -- accessors ----------------------------------------------------------------------------

#[test]
fn sym_accessors_read_derivative_and_momentum() {
    use regolith_sym::{Func, Sym};
    let th = sym("th", "rad");
    let thd = Sym::dot(&th);
    assert_eq!(Sym::name(&thd), "th");
    assert_eq!(Sym::time_order(&thd), 1);
    assert_eq!(Sym::unit(&thd).symbol(), "rad");
    assert_eq!(Sym::label(&thd), "th'");
    let p = Sym::momentum_of(&th);
    assert!(Sym::is_momentum(&p) && !Sym::is_momentum(&th));
    assert_eq!(Sym::name(&p), "p_th");
    let x = v(&th);
    same(&Expr::apply(&x, Func::Sin), &x.sin());
}

#[test]
fn fuel_accessors_spend_and_report_left() {
    let mut f = Fuel::new(5);
    Fuel::spend(&mut f, 2).unwrap();
    assert_eq!(Fuel::left(&f), 3);
    let e: SymError = Fuel::spend(&mut f, 4).unwrap_err();
    assert_eq!(SymError::code(&e), Some("R26340 sym_fuel_exceeded"));
    assert_eq!(Fuel::left(&f), 0);
}

#[test]
fn sym_error_code_accessor_names_the_code() {
    let l = SymError::AlgebraicLoop("x".into());
    assert_eq!(SymError::code(&l), Some("R26339 dynamics_algebraic_loop"));
    assert_eq!(
        SymError::code(&SymError::Unproved("singular_hessian")),
        None
    );
}
