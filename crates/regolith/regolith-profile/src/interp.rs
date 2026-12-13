//! Table interpolation (lithos 4.7): admitted only with a declared derivative or Lipschitz
//! bound, so the result encloses the tabulated function, not just the interpolant.

use regolith_num::{Exact, Interval};

use crate::ProfileError;

/// The interpolation method of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Piecewise linear between neighbouring knots.
    Linear,
}

/// The declared regularity bound that admits a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bound {
    /// `|f'| <= L` (a Lipschitz constant): the enclosure is the meet of the two neighbour
    /// cones `y_i +- L |x - x_i|`.
    Lipschitz(Exact),
    /// `|f''| <= M`: the enclosure is the linear interpolant `+- M (x - x_i)(x_{i+1} - x) / 2`.
    Curvature(Exact),
}

/// A tabulated function: strictly increasing knots `xs`, values `ys`, a method and the
/// declared bound (`None` is not admitted by `interpolate`).
#[derive(Clone, Debug)]
pub struct Table {
    xs: Vec<Exact>,
    ys: Vec<Exact>,
    method: Method,
    bound: Option<Bound>,
}

impl Table {
    /// A table.
    ///
    /// # Errors
    /// `ProfileError::TableShape` for fewer than two knots, unequal lengths, knots not
    /// strictly increasing, or a negative bound.
    pub fn new(
        xs: Vec<Exact>,
        ys: Vec<Exact>,
        method: Method,
        bound: Option<Bound>,
    ) -> Result<Table, ProfileError> {
        if xs.len() < 2 {
            return Err(ProfileError::TableShape("fewer than two knots"));
        }
        if xs.len() != ys.len() {
            return Err(ProfileError::TableShape("knot and value counts differ"));
        }
        if xs.windows(2).any(|w| w[0] >= w[1]) {
            return Err(ProfileError::TableShape("knots not strictly increasing"));
        }
        if let Some(Bound::Lipschitz(k) | Bound::Curvature(k)) = &bound
            && k.signum() < 0
        {
            return Err(ProfileError::TableShape("negative bound"));
        }
        Ok(Table {
            xs,
            ys,
            method,
            bound,
        })
    }

    /// The method.
    pub fn method(&self) -> Method {
        self.method
    }
}

fn e(r: Result<Exact, regolith_num::NumError>) -> Result<Exact, ProfileError> {
    r.map_err(|_| ProfileError::MixedPiPowers)
}

/// An enclosure of the tabulated function at `x`; a point at a knot.
///
/// # Errors
/// `ProfileError::BoundMissing` without a declared bound; `ProfileError::OutOfDomain` for `x`
/// outside the knots; `ProfileError::BoundViolated` when the neighbouring data break a
/// Lipschitz bound; `ProfileError::MixedPiPowers` when values do not combine exactly.
///
/// # Panics
/// Never: an interior `x` has a knot below it.
pub fn interpolate(table: &Table, x: &Exact) -> Result<Interval<Exact>, ProfileError> {
    let bound = table.bound.as_ref().ok_or(ProfileError::BoundMissing)?;
    let (xs, ys) = (&table.xs, &table.ys);
    if x < &xs[0] || x > &xs[xs.len() - 1] {
        return Err(ProfileError::OutOfDomain);
    }
    if let Some(k) = xs.iter().position(|k| k == x) {
        return Ok(Interval::point(ys[k].clone()));
    }
    // xs[i] < x < xs[i + 1]
    let i = xs.iter().rposition(|k| k < x).expect("x > xs[0]");
    let (x0, x1, y0, y1) = (&xs[i], &xs[i + 1], &ys[i], &ys[i + 1]);
    let d0 = e(x.checked_sub(x0))?;
    let d1 = e(x1.checked_sub(x))?;
    let h = e(x1.checked_sub(x0))?;
    let dy = e(y1.checked_sub(y0))?;
    let (lo, hi) = match bound {
        Bound::Lipschitz(l) => {
            let slope = e(dy.checked_div(&h))?;
            let mag = if slope.signum() < 0 { -slope } else { slope };
            if &mag > l {
                return Err(ProfileError::BoundViolated);
            }
            let r0 = e(l.checked_mul(&d0))?;
            let r1 = e(l.checked_mul(&d1))?;
            let lo = e(y0.checked_sub(&r0))?.max(e(y1.checked_sub(&r1))?);
            let hi = e(y0.checked_add(&r0))?.min(e(y1.checked_add(&r1))?);
            (lo, hi)
        }
        Bound::Curvature(m) => {
            let lin = e(y0.checked_add(&e(dy.checked_mul(&e(d0.checked_div(&h))?))?))?;
            let rem =
                e(e(m.checked_mul(&e(d0.checked_mul(&d1))?))?.checked_div(&Exact::from_int(2)))?;
            (e(lin.checked_sub(&rem))?, e(lin.checked_add(&rem))?)
        }
    };
    Interval::new(lo, hi).map_err(|_| ProfileError::BoundViolated)
}
