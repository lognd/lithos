//! `Band<Q>`: representation, propagation and the `.wc`, `.sens` accessors (lithos 4.4, 4.7).

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

use regolith_num::{Exact, Interval};
use regolith_units::{Base, Dim, Unit};

use crate::elem::{
    self, SLOPE_BITS, abs, add_err, add_hi, add_lo, approx, div, half, hi, int, lo, mid_rad, mul,
    radd, round_toward_zero, rsub,
};
use crate::{
    Axis, BandError, ElemFn, Kink, Sens, Source, SourceClass, SourceForm, SourceId, same_dim,
};

/// The coefficient of one named source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Coef {
    Box(Exact),
    Disc(Exact, Exact),
}

impl Coef {
    fn is_zero(&self) -> bool {
        match self {
            Coef::Box(a) => a.is_zero(),
            Coef::Disc(u, v) => u.is_zero() && v.is_zero(),
        }
    }

    /// `|a|` for a box, `hi(sqrt(u^2 + v^2))` for a disc: a rational upper bound.
    pub(crate) fn radius(&self) -> Exact {
        match self {
            Coef::Box(a) => hi(&abs(a)),
            Coef::Disc(u, v) => {
                let s = add_hi(&mul(u, u), &mul(v, v));
                elem::sqrt_enc(&s).1
            }
        }
    }

    fn scale(&self, k: &Exact) -> Coef {
        match self {
            Coef::Box(a) => Coef::Box(mul(a, k)),
            Coef::Disc(u, v) => Coef::Disc(mul(u, k), mul(v, k)),
        }
    }

    /// `self + o`, plus the error radius of a pi-power mix.
    fn add(&self, o: &Coef) -> (Coef, Exact) {
        if let (Coef::Box(a), Coef::Box(b)) = (self, o) {
            let (s, e) = add_err(a, b);
            return (Coef::Box(s), e);
        }
        let (au, av) = self.uv();
        let (bu, bv) = o.uv();
        let (u, e1) = add_err(&au, &bu);
        let (v, e2) = add_err(&av, &bv);
        (Coef::Disc(u, v), radd(&e1, &e2))
    }

    fn uv(&self) -> (Exact, Exact) {
        match self {
            Coef::Box(a) => (a.clone(), Exact::zero()),
            Coef::Disc(u, v) => (u.clone(), v.clone()),
        }
    }
}

/// One named term.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Term {
    pub(crate) class: SourceClass,
    pub(crate) coef: Coef,
    /// The sensitivity slot `dy/dx_k * t_k` (dual-number pass at nominal; informative).
    pub(crate) deriv: Coef,
}

/// A value with a tolerance: `x0 + sum_k a_k e_k + r e_fresh` plus its kink list (lithos 4.4).
pub struct Band<Q> {
    pub(crate) x0: Exact,
    pub(crate) terms: BTreeMap<SourceId, Term>,
    pub(crate) remainder: Exact,
    pub(crate) kinks: Vec<Kink>,
    pub(crate) conservative: bool,
    pub(crate) dim: Dim,
    _q: PhantomData<fn() -> Q>,
}

impl<Q> Clone for Band<Q> {
    fn clone(&self) -> Self {
        Band {
            x0: self.x0.clone(),
            terms: self.terms.clone(),
            remainder: self.remainder.clone(),
            kinks: self.kinks.clone(),
            conservative: self.conservative,
            dim: self.dim,
            _q: PhantomData,
        }
    }
}

impl<Q> fmt::Debug for Band<Q> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Band")
            .field("x0", &self.x0)
            .field("terms", &self.terms)
            .field("remainder", &self.remainder)
            .field("kinks", &self.kinks)
            .field("conservative", &self.conservative)
            .field("dim", &crate::dim_text(&self.dim))
            .finish()
    }
}

fn merge_kinks(a: &[Kink], b: &[Kink]) -> Vec<Kink> {
    let mut out = a.to_vec();
    for k in b {
        if !out.contains(k) {
            out.push(k.clone());
        }
    }
    out
}

impl<Q> Band<Q> {
    fn raw(x0: Exact) -> Band<Q> {
        Band {
            x0,
            terms: BTreeMap::new(),
            remainder: Exact::zero(),
            kinks: Vec::new(),
            conservative: false,
            dim: Dim::dimensionless(),
            _q: PhantomData,
        }
    }

    pub(crate) fn cast<R>(self) -> Band<R> {
        Band {
            x0: self.x0,
            terms: self.terms,
            remainder: self.remainder,
            kinks: self.kinks,
            conservative: self.conservative,
            dim: self.dim,
            _q: PhantomData,
        }
    }

    /// A band written in `unit`, carried into coherent SI: every magnitude times the unit's
    /// scale, then the offset of an absolute temperature added to `x0`.
    fn into_si(self, unit: &Unit) -> Band<Q> {
        let mut b = self.scale(unit.scale());
        if let Some(o) = unit.offset() {
            let (x0, e) = add_err(&b.x0, o);
            b.x0 = x0;
            b.remainder = radd(&b.remainder, &e);
            b.conservative |= !e.is_zero();
        }
        b.dim = unit.dim();
        b
    }

    /// The runtime dimension; every magnitude is in its coherent SI unit.
    pub fn dim(&self) -> Dim {
        self.dim
    }

    /// An exact value `x` of `unit` (no source).
    pub fn exact(x: Exact, unit: &Unit) -> Band<Q> {
        Band::raw(x).into_si(unit)
    }

    /// `x0` plus one source, both in `unit`: a box gives `x0 + t e`, a disc `x0 + t u`, an
    /// authored fresh source a box term under its id, an enclosure fresh source the remainder `t`.
    pub fn from_source(x0: Exact, s: &Source, unit: &Unit) -> Band<Q> {
        let mut b = Band::raw(x0);
        let coef = match (s.form, s.class) {
            (SourceForm::Fresh, SourceClass::Enclosure) => {
                b.remainder = hi(&abs(&s.bound));
                return b.into_si(unit);
            }
            (SourceForm::Disc, _) => Coef::Disc(s.bound.clone(), Exact::zero()),
            _ => Coef::Box(s.bound.clone()),
        };
        b.insert(s.id.clone(), s.class, coef);
        b.into_si(unit)
    }

    /// `x0 + a_u u + a_v v` over a disc source, in `unit`.
    pub fn from_disc(x0: Exact, s: &Source, a_u: &Exact, a_v: &Exact, unit: &Unit) -> Band<Q> {
        let mut b = Band::raw(x0);
        b.insert(s.id.clone(), s.class, Coef::Disc(a_u.clone(), a_v.clone()));
        b.into_si(unit)
    }

    /// `x.tol(-minus, +plus)` in `unit`: the range `x - minus ..= x + plus` over one source; the
    /// asymmetric bounds shift `x0` and scale the coefficient.
    pub fn tol(x: &Exact, s: &Source, minus: &Exact, plus: &Exact, unit: &Unit) -> Band<Q> {
        let (shift, e1) = add_err(plus, &-minus.clone());
        let (x0, e2) = add_err(x, &half(&shift));
        let (a, e3) = add_err(plus, minus);
        let mut b = Band::raw(x0);
        b.remainder = radd(&radd(&half(&e1), &e2), &half(&e3));
        b.insert(s.id.clone(), s.class, Coef::Box(half(&a)));
        b.into_si(unit)
    }

    /// A fresh enclosure `lo..=hi` of `unit` (a measured reading, an enclosure record): one new
    /// variable with no identity, so it never cancels.
    pub fn enclosure(iv: &Interval<Exact>, unit: &Unit) -> Band<Q> {
        let (m, r) = mid_rad(&lo(iv.lo()), &hi(iv.hi()));
        let mut b = Band::raw(m);
        b.remainder = r;
        b.into_si(unit)
    }

    /// A fresh authored interval `lo..=hi` of `unit` (design): a box term under `id`.
    pub fn authored(id: SourceId, iv: &Interval<Exact>, unit: &Unit) -> Band<Q> {
        let (m, r) = mid_rad(&lo(iv.lo()), &hi(iv.hi()));
        let mut b = Band::raw(m);
        b.insert(id, SourceClass::Design, Coef::Box(r));
        b.into_si(unit)
    }

    /// The band of a caller that has exact partials: `x0 + sum_i d_i * (b_i - b_i.nominal)`
    /// plus a fresh `remainder` (lithos 4.10; `regolith-sym` builds bands this way). `x0`, each
    /// `d_i` (per SI unit of `b_i`) and `remainder` are in `unit`; the result has its dimension.
    #[allow(clippy::needless_pass_by_value)] // the IC-BAND signature
    pub fn linear(
        x0: Exact,
        partials: &[(Band<()>, Exact)],
        remainder: Exact,
        unit: &Unit,
    ) -> Band<Q> {
        let mut acc: Band<()> = Band::raw(x0);
        for (b, d) in partials {
            let mut c = b.clone();
            c.x0 = Exact::zero();
            acc = acc.combine(&c.scale(d), &Exact::one());
        }
        acc.remainder = radd(&acc.remainder, &hi(&abs(&remainder)));
        acc.cast::<Q>().into_si(unit)
    }

    fn insert(&mut self, id: SourceId, class: SourceClass, coef: Coef) {
        if coef.is_zero() {
            return;
        }
        self.terms.insert(
            id,
            Term {
                class,
                deriv: coef.clone(),
                coef,
            },
        );
    }

    // ---- linear propagation ----

    fn combine(&self, o: &Band<Q>, k: &Exact) -> Band<Q> {
        let (x0, mut err) = add_err(&self.x0, &mul(&o.x0, k));
        let mut terms = self.terms.clone();
        for (id, t) in &o.terms {
            let tc = t.coef.scale(k);
            let td = t.deriv.scale(k);
            match terms.get_mut(id) {
                Some(s) => {
                    let (c, e) = s.coef.add(&tc);
                    let (dv, _) = s.deriv.add(&td);
                    err = radd(&err, &e);
                    s.coef = c;
                    s.deriv = dv;
                }
                None => {
                    terms.insert(
                        id.clone(),
                        Term {
                            class: t.class,
                            coef: tc,
                            deriv: td,
                        },
                    );
                }
            }
        }
        terms.retain(|_, t| !(t.coef.is_zero() && t.deriv.is_zero()));
        let r = radd(
            &radd(&self.remainder, &mul(&o.remainder, &hi(&abs(k)))),
            &err,
        );
        Band {
            x0,
            terms,
            remainder: r,
            kinks: merge_kinks(&self.kinks, &o.kinks),
            conservative: self.conservative || o.conservative || !err.is_zero(),
            dim: self.dim,
            _q: PhantomData,
        }
    }

    /// `self + o`; shared sources cancel exactly.
    ///
    /// # Errors
    /// `R25301 kind_mismatch` (or `R25314 angle_exponent_mismatch`) on unequal dimensions.
    pub fn add(&self, o: &Band<Q>) -> Result<Band<Q>, BandError> {
        same_dim("+", self.dim, o.dim)?;
        Ok(self.combine(o, &Exact::one()))
    }

    /// `self - o`; shared sources cancel exactly.
    ///
    /// # Errors
    /// `R25301 kind_mismatch` (or `R25314 angle_exponent_mismatch`) on unequal dimensions.
    pub fn sub(&self, o: &Band<Q>) -> Result<Band<Q>, BandError> {
        same_dim("-", self.dim, o.dim)?;
        Ok(self.combine(o, &int(-1)))
    }

    /// `-self`.
    #[must_use]
    pub fn neg(&self) -> Band<Q> {
        self.scale(&int(-1))
    }

    /// `k * self`, exact.
    #[must_use]
    pub fn scale(&self, k: &Exact) -> Band<Q> {
        let mut b = self.clone();
        b.x0 = mul(&self.x0, k);
        for t in b.terms.values_mut() {
            t.coef = t.coef.scale(k);
            t.deriv = t.deriv.scale(k);
        }
        b.terms
            .retain(|_, t| !(t.coef.is_zero() && t.deriv.is_zero()));
        b.remainder = mul(&self.remainder, &hi(&abs(k)));
        b
    }

    // ---- nonlinear propagation ----

    /// `rad(x) = sum |a_k| + sum_disc hi(sqrt(a_u^2 + a_v^2)) + r`, a rational upper bound.
    pub(crate) fn rad(&self) -> Exact {
        self.terms.values().fold(self.remainder.clone(), |acc, t| {
            radd(&acc, &t.coef.radius())
        })
    }

    fn is_point(&self) -> bool {
        self.remainder.is_zero() && self.terms.values().all(|t| t.coef.is_zero())
    }

    /// `self * o` (lithos 4.7): `z0 = x0 y0`, `z_k = x0 y_k + y0 x_k`,
    /// `rz = |x0| ry + |y0| rx + rad(x) rad(y)`; conservative when that product is non-zero.
    /// The dimension is the product of the operands' dimensions.
    ///
    /// # Errors
    /// `DimOverflow` when a dimension exponent overflows `i32`.
    pub fn mul<R, S>(&self, o: &Band<R>) -> Result<Band<S>, BandError> {
        let dim = self
            .dim
            .mul(&o.dim)
            .ok_or(BandError::DimOverflow { op: "*" })?;
        let mut z: Band<S> = self.mul_raw(o);
        z.dim = dim;
        Ok(z)
    }

    fn mul_raw<R, S>(&self, o: &Band<R>) -> Band<S> {
        let x: Band<()> = self.clone().cast();
        let y: Band<()> = o.clone().cast();
        let z0 = mul(&x.x0, &y.x0);
        // x0 * y + y0 * x, minus the doubled nominal, as an exact linear combination
        let mut a = y.scale(&x.x0);
        a.remainder = Exact::zero();
        let mut b = x.scale(&y.x0);
        b.remainder = Exact::zero();
        a.x0 = Exact::zero();
        b.x0 = Exact::zero();
        let mut z = a.combine(&b, &Exact::one());
        z.x0 = z0;
        let prod = mul(&x.rad(), &y.rad());
        let rz = radd(
            &radd(
                &mul(&hi(&abs(&x.x0)), &y.remainder),
                &mul(&hi(&abs(&y.x0)), &x.remainder),
            ),
            &prod,
        );
        z.remainder = radd(&z.remainder, &rz);
        z.conservative = z.conservative || x.conservative || y.conservative || !prod.is_zero();
        z.kinks = merge_kinks(&x.kinks, &y.kinks);
        z.cast()
    }

    /// `self / o = self * (1/o)`; the dimension is the quotient of the operands'.
    ///
    /// # Errors
    /// `R25414 operand_outside_domain` when `o.wc()` contains zero; `DimOverflow`.
    pub fn div<R, S>(&self, o: &Band<R>) -> Result<Band<S>, BandError> {
        let r: Band<()> = o.apply(ElemFn::Recip)?;
        self.mul(&r)
    }

    /// The dimension of `f(self)`: `exp`, `ln` and `atan` take a dimensionless operand, `sin`
    /// and `cos` a dimensionless one or an angle, all four give a dimensionless result; `abs`
    /// keeps the dimension and `1/x`, `sqrt`, `x^n` raise it to `-1`, `1/2`, `n`.
    fn elem_dim(&self, f: ElemFn) -> Result<Dim, BandError> {
        let op = f.name();
        let one = Dim::dimensionless();
        let power = |p: i32, q: i32| self.dim.pow(p, q).ok_or(BandError::DimOverflow { op });
        match f {
            ElemFn::Abs => Ok(self.dim),
            ElemFn::Recip => power(-1, 1),
            ElemFn::Sqrt => power(1, 2),
            ElemFn::Pow(n) => power(n, 1),
            ElemFn::Sin | ElemFn::Cos if self.dim == Dim::base(Base::Rad) => Ok(one),
            ElemFn::Exp | ElemFn::Ln | ElemFn::Atan | ElemFn::Sin | ElemFn::Cos => {
                if self.dim == one {
                    Ok(one)
                } else {
                    Err(BandError::KindMismatch {
                        op,
                        left: Box::new(self.dim),
                        right: Box::new(one),
                    })
                }
            }
        }
    }

    /// `f(self)` by the profile's affine form (lithos 4.7): a fresh remainder, conservative.
    ///
    /// # Errors
    /// `R25301 kind_mismatch` for a dimensioned operand of `exp`, `ln`, `sin`, `cos`;
    /// `R25414 operand_outside_domain` when the operand band leaves the domain of `1/x`,
    /// `sqrt` or `ln`; `NotInline` for `atan`; `OutOfRange` for `exp` beyond `|x| <= 2^10`.
    pub fn apply<R>(&self, f: ElemFn) -> Result<Band<R>, BandError> {
        if f == ElemFn::Atan {
            return Err(BandError::NotInline { op: f.name() });
        }
        let dim = self.elem_dim(f)?;
        let mut z: Band<R> = match f {
            ElemFn::Abs => self.abs_kink("abs").cast(),
            ElemFn::Pow(n) => self.pow(n)?,
            ElemFn::Sin | ElemFn::Cos => self.trig(f == ElemFn::Sin).cast(),
            _ => self.min_range(f)?,
        };
        z.dim = dim;
        Ok(z)
    }

    fn pow<R>(&self, n: i32) -> Result<Band<R>, BandError> {
        if n == 0 {
            return Ok(Band::raw(Exact::one()));
        }
        let mut acc: Band<()> = self.clone().cast();
        for _ in 1..n.unsigned_abs() {
            acc = acc.mul_raw(self);
        }
        if n < 0 {
            acc.min_range(ElemFn::Recip)
        } else {
            Ok(acc.cast())
        }
    }

    fn min_range<R>(&self, f: ElemFn) -> Result<Band<R>, BandError> {
        let op = f.name();
        let w = self.wc();
        let (a, b) = (lo(w.lo()), hi(w.hi()));
        let zero = Exact::zero();
        let outside = match f {
            ElemFn::Recip => a <= zero && b >= zero,
            ElemFn::Sqrt => a < zero,
            ElemFn::Ln => a <= zero,
            _ => !(elem::exp_arg_ok(&a) && elem::exp_arg_ok(&b)),
        };
        if outside {
            return Err(if f == ElemFn::Exp {
                BandError::OutOfRange { op }
            } else {
                BandError::OperandOutsideDomain { op }
            });
        }
        let fenc = |x: &Exact| -> (Exact, Exact) {
            match f {
                ElemFn::Recip => {
                    let r = div(&Exact::one(), x);
                    (r.clone(), r)
                }
                ElemFn::Sqrt => elem::sqrt_enc(x),
                ElemFn::Exp => elem::exp_enc(x),
                _ => elem::ln_enc(x),
            }
        };
        // derivative at nominal for the sensitivity slots (informative)
        let fprime = match f {
            ElemFn::Recip => approx(&-div(&Exact::one(), &mul(&self.x0, &self.x0))),
            ElemFn::Sqrt => {
                let (l, h) = elem::sqrt_enc(&self.x0);
                let m = half(&radd(&l, &h));
                if m.is_zero() {
                    Exact::zero()
                } else {
                    approx(&div(&Exact::one(), &mul(&int(2), &m)))
                }
            }
            ElemFn::Exp => {
                let (l, h) = elem::exp_enc(&self.x0);
                approx(&half(&radd(&l, &h)))
            }
            _ => approx(&div(&Exact::one(), &self.x0)),
        };
        if self.is_point() {
            let (l, h) = fenc(&self.x0);
            let mut z = Band::raw(Exact::zero());
            if l == h {
                z.x0 = l;
            } else {
                let (m, r) = mid_rad(&l, &h);
                z.x0 = m;
                z.remainder = r;
                z.conservative = true;
            }
            z.conservative |= self.conservative;
            z.kinks.clone_from(&self.kinks);
            return Ok(z);
        }
        // slope at the end where |f'| is least, its enclosure end nearer zero, rounded toward zero
        let s_raw = match f {
            ElemFn::Sqrt => div(&Exact::one(), &mul(&int(2), &elem::sqrt_enc(&b).1)),
            ElemFn::Exp => elem::exp_enc(&a).0,
            ElemFn::Ln => div(&Exact::one(), &b),
            _ => {
                let m = if abs(&a) > abs(&b) { &a } else { &b };
                -div(&Exact::one(), &mul(m, m))
            }
        };
        let s = round_toward_zero(&s_raw, SLOPE_BITS);
        let (fal, fah) = fenc(&a);
        let (fbl, fbh) = fenc(&b);
        let (sa, sb) = (mul(&s, &a), mul(&s, &b));
        let g_lo = rsub(&fal, &sa).min(rsub(&fbl, &sb));
        let g_hi = rsub(&fah, &sa).max(rsub(&fbh, &sb));
        let (gm, gr) = mid_rad(&g_lo, &g_hi);
        let (z0, e) = add_err(&mul(&s, &self.x0), &gm);
        let mut z = Band::raw(z0);
        for (id, t) in &self.terms {
            z.terms.insert(
                id.clone(),
                Term {
                    class: t.class,
                    coef: t.coef.scale(&s),
                    deriv: t.deriv.scale(&fprime),
                },
            );
        }
        z.terms
            .retain(|_, t| !(t.coef.is_zero() && t.deriv.is_zero()));
        z.remainder = radd(&radd(&mul(&abs(&s), &self.remainder), &gr), &e);
        z.conservative = true;
        z.kinks.clone_from(&self.kinks);
        Ok(z)
    }

    fn trig(&self, odd: bool) -> Band<Q> {
        let w = self.wc();
        let (l, h) = elem::trig_range(w.lo(), w.hi(), odd);
        let (m, r) = mid_rad(&l, &h);
        let mut z = Band::raw(m);
        z.remainder = r;
        // dual-number slot: f'(x0) = cos(x0) or -sin(x0), approximated at nominal
        let x0 = lo(&self.x0);
        let (dl, dh) = elem::trig_at(&x0, !odd);
        let mut fp = approx(&half(&radd(&dl, &dh)));
        if !odd {
            fp = -fp;
        }
        for (id, t) in &self.terms {
            z.terms.insert(
                id.clone(),
                Term {
                    class: t.class,
                    coef: Coef::Box(Exact::zero()),
                    deriv: t.deriv.scale(&fp),
                },
            );
        }
        z.terms.retain(|_, t| !t.deriv.is_zero());
        z.conservative = !z.remainder.is_zero() || self.conservative;
        z.kinks.clone_from(&self.kinks);
        z
    }

    /// `abs` with the kink rule: the active branch exactly when the kink lies outside the
    /// range, otherwise the hull `0..=max(|lo|, |hi|)` as a fresh variable, conservative.
    fn abs_kink(&self, op: &'static str) -> Band<Q> {
        let w = self.wc();
        let zero = Exact::zero();
        if *w.lo() >= zero {
            return self.clone();
        }
        if *w.hi() <= zero {
            return self.neg();
        }
        let m = hi(&abs(w.lo())).max(hi(w.hi()));
        let (c, r) = mid_rad(&zero, &m);
        let mut z = Band::raw(c);
        z.remainder = r;
        z.conservative = true;
        z.dim = self.dim;
        let sign = if self.x0.signum() < 0 {
            int(-1)
        } else {
            Exact::one()
        };
        let mut reached = Vec::new();
        for (id, t) in &self.terms {
            if !t.coef.is_zero() {
                reached.push(id.clone());
            }
            z.terms.insert(
                id.clone(),
                Term {
                    class: t.class,
                    coef: Coef::Box(Exact::zero()),
                    deriv: t.deriv.scale(&sign),
                },
            );
        }
        z.terms.retain(|_, t| !t.deriv.is_zero());
        z.kinks.clone_from(&self.kinks);
        z.kinks.push(Kink {
            op,
            sources: reached,
        });
        z
    }

    /// `max(self, o) = (self + o + |self - o|) / 2`; the kink rule applies to the difference.
    ///
    /// # Errors
    /// `R25301 kind_mismatch` (or `R25314 angle_exponent_mismatch`) on unequal dimensions.
    pub fn max(&self, o: &Band<Q>) -> Result<Band<Q>, BandError> {
        same_dim("max", self.dim, o.dim)?;
        Ok(self.max_raw(o))
    }

    /// `min(self, o) = (self + o - |self - o|) / 2`.
    ///
    /// # Errors
    /// `R25301 kind_mismatch` (or `R25314 angle_exponent_mismatch`) on unequal dimensions.
    pub fn min(&self, o: &Band<Q>) -> Result<Band<Q>, BandError> {
        same_dim("min", self.dim, o.dim)?;
        Ok(self.min_raw(o))
    }

    fn max_raw(&self, o: &Band<Q>) -> Band<Q> {
        let one = Exact::one();
        let d = self.combine(o, &int(-1)).abs_kink("max");
        self.combine(o, &one)
            .combine(&d, &one)
            .scale(&elem::one_half())
    }

    fn min_raw(&self, o: &Band<Q>) -> Band<Q> {
        let one = Exact::one();
        let d = self.combine(o, &int(-1)).abs_kink("min");
        self.combine(o, &one)
            .combine(&d, &int(-1))
            .scale(&elem::one_half())
    }

    /// Saturation to `lo..=hi` (coherent SI of the band's dimension): `min(max(self, lo), hi)`.
    #[must_use]
    pub fn saturate(&self, lo: &Exact, hi: &Exact) -> Band<Q> {
        self.max_raw(&Band::raw(lo.clone()))
            .min_raw(&Band::raw(hi.clone()))
    }

    // ---- accessors ----

    /// `x0`: every source at nominal (the asymmetric shift included).
    pub fn nominal(&self) -> Exact {
        self.x0.clone()
    }

    /// `x0 +/- rad` as `lo..=hi`.
    ///
    /// # Panics
    /// Never: the radius is non-negative.
    pub fn wc(&self) -> Interval<Exact> {
        let r = self.rad();
        Interval::new(add_lo(&self.x0, &-r.clone()), add_hi(&self.x0, &r)).expect("rad >= 0")
    }

    /// Whether any remainder or kink hull was taken.
    pub fn is_conservative(&self) -> bool {
        self.conservative
    }

    /// The fresh remainder `r` (rational, `>= 0`). `.stat` excludes it; a report prints it as
    /// `linearization_error`.
    pub fn remainder(&self) -> Exact {
        self.remainder.clone()
    }

    /// The kinks the value passed through.
    pub fn kinks(&self) -> &[Kink] {
        &self.kinks
    }

    /// `.sens`: `s_k` per source coordinate, ordered by `|s_k|` descending, then source.
    pub fn sens(&self) -> Vec<Sens> {
        let mut out = Vec::new();
        for (id, t) in &self.terms {
            match &t.deriv {
                Coef::Box(a) => out.push(Sens {
                    source: id.clone(),
                    axis: Axis::Box,
                    s: a.clone(),
                }),
                Coef::Disc(u, v) => {
                    out.push(Sens {
                        source: id.clone(),
                        axis: Axis::U,
                        s: u.clone(),
                    });
                    out.push(Sens {
                        source: id.clone(),
                        axis: Axis::V,
                        s: v.clone(),
                    });
                }
            }
        }
        out.sort_by(|x, y| {
            abs(&y.s)
                .cmp(&abs(&x.s))
                .then_with(|| x.source.cmp(&y.source))
                .then_with(|| x.axis.cmp(&y.axis))
        });
        out
    }

    /// `a_k` of a box source in the band's unit (normalised source); zero when absent or a disc.
    /// For an affine slack `2 * abs(a_k)` is the swing `hil_debt` sums (CANON K35).
    pub fn coefficient(&self, s: &SourceId) -> Exact {
        match self.terms.get(s).map(|t| &t.coef) {
            Some(Coef::Box(a)) => a.clone(),
            _ => Exact::zero(),
        }
    }

    /// `(a_u, a_v)` of a disc source.
    pub fn disc_coefficients(&self, s: &SourceId) -> Option<(Exact, Exact)> {
        match self.terms.get(s).map(|t| &t.coef) {
            Some(Coef::Disc(u, v)) => Some((u.clone(), v.clone())),
            _ => None,
        }
    }

    /// The band with each design source of `point` replaced by its exact value (a disc source
    /// appears twice, `u` then `v`); every other source keeps its full range.
    #[must_use]
    pub fn at_point(&self, point: &[(SourceId, Exact)]) -> Band<Q> {
        let mut coords: BTreeMap<&SourceId, Vec<&Exact>> = BTreeMap::new();
        for (id, e) in point {
            coords.entry(id).or_default().push(e);
        }
        let mut z = self.clone();
        let mut err = Exact::zero();
        for (id, t) in &self.terms {
            if t.class != SourceClass::Design {
                continue;
            }
            let Some(c) = coords.get(id) else { continue };
            let v = match (&t.coef, c.as_slice()) {
                (Coef::Box(a), [e, ..]) => mul(a, e),
                (Coef::Disc(u, v), [eu, ev, ..]) => {
                    let (s, e) = add_err(&mul(u, eu), &mul(v, ev));
                    err = radd(&err, &e);
                    s
                }
                _ => continue,
            };
            let (x0, e) = add_err(&z.x0, &v);
            z.x0 = x0;
            err = radd(&err, &e);
            z.terms.remove(id);
        }
        z.remainder = radd(&z.remainder, &err);
        z
    }

    pub(crate) fn terms(&self) -> &BTreeMap<SourceId, Term> {
        &self.terms
    }
}
