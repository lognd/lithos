//! The CANON K5 E1 narrowing predicate and `drift` (lithos 4.4 Narrowing, 4.9 Life and drift).

use std::collections::BTreeMap;
use std::fmt;

use regolith_num::{Exact, Interval};
use regolith_units::{Dim, Unit};

use crate::band::Coef;
use crate::elem::{add_err, hi, int, lo, mid_rad, mul, radd, rsub};
use crate::{Band, SourceClass, SourceId};

/// A box over named sources, in normalised source coordinates (`-1..=1` is a box source's
/// whole domain); sorted by `SourceId`.
#[derive(Clone, Debug)]
pub struct SourceBox {
    axes: Vec<(SourceId, Interval<Exact>)>,
}

impl SourceBox {
    /// A box; the axes are sorted by id.
    pub fn new(mut axes: Vec<(SourceId, Interval<Exact>)>) -> SourceBox {
        axes.sort_by(|a, b| a.0.cmp(&b.0));
        SourceBox { axes }
    }

    /// The axes.
    pub fn axes(&self) -> &[(SourceId, Interval<Exact>)] {
        &self.axes
    }
}

/// Which side of the widened old band the new band leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Below.
    Lo,
    /// Above.
    Hi,
}

/// Why a fit does not narrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NarrowBreach {
    /// `R26330 narrow_not_enclosed`: the new band leaves the old band widened by instrument
    /// resolution and the serial hull at some point of the covered box.
    NotEnclosed {
        /// The side.
        side: Side,
        /// How far (a rational upper bound).
        by: Exact,
    },
    /// `R26326 fit_escapes_envelope`: a covered-box axis leaves its source's domain.
    EscapesEnvelope {
        /// The axis.
        source: SourceId,
    },
    /// `R25301 kind_mismatch`: the new and old bands have unequal dimensions.
    KindMismatch {
        /// The new band's dimension.
        new: Box<Dim>,
        /// The old band's dimension.
        old: Box<Dim>,
    },
}

impl NarrowBreach {
    /// The diagnostic code and name.
    pub fn code(&self) -> &'static str {
        match self {
            NarrowBreach::NotEnclosed { .. } => "R26330 narrow_not_enclosed",
            NarrowBreach::EscapesEnvelope { .. } => "R26326 fit_escapes_envelope",
            NarrowBreach::KindMismatch { .. } => "R25301 kind_mismatch",
        }
    }
}

impl fmt::Display for NarrowBreach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NarrowBreach::NotEnclosed { side, by } => {
                write!(
                    f,
                    "{}: new band leaves the old band ({side:?} side) by {by:?}",
                    self.code()
                )
            }
            NarrowBreach::EscapesEnvelope { source } => write!(
                f,
                "{}: covered box leaves the domain of {}/{}",
                self.code(),
                source.instance(),
                source.site()
            ),
            NarrowBreach::KindMismatch { new, old } => write!(
                f,
                "{}: new band of dimension {} narrows an old band of dimension {}",
                self.code(),
                crate::dim_text(new),
                crate::dim_text(old)
            ),
        }
    }
}

impl std::error::Error for NarrowBreach {}

/// The pinned part (design box terms on a covered axis) and the radius of everything else.
fn split<Q>(
    b: &Band<Q>,
    covered: &BTreeMap<&SourceId, &Interval<Exact>>,
) -> (BTreeMap<SourceId, Exact>, Exact) {
    let mut pinned = BTreeMap::new();
    let mut rest = b.remainder();
    for (id, t) in b.terms() {
        match (&t.coef, t.class) {
            (Coef::Box(a), SourceClass::Design) if covered.contains_key(id) => {
                pinned.insert(id.clone(), a.clone());
            }
            (c, _) => rest = radd(&rest, &c.radius()),
        }
    }
    (pinned, rest)
}

/// CANON K5 E1 with K17: the `#fit=n+1` band `new` must lie inside `old` widened by
/// `instrument_res` and `serial_hull`, pointwise over `covered_box`. The axes of
/// `covered_box` are pinned (the check holds at every point of them); every other source
/// ranges over its whole domain on both sides (set inclusion). A short fit (serials below
/// `min_serials`, `R26331 fit_serials_short`) narrows nothing and is the caller's check.
///
/// # Errors
/// `R25301 kind_mismatch` when `new` and `old` have unequal dimensions;
/// `R26326 fit_escapes_envelope` when a covered axis leaves `-1..=1`;
/// `R26330 narrow_not_enclosed` when the new band leaves the widened old one.
///
/// # Panics
/// Never: `-1..=1` is ordered.
pub fn narrows_ok<Q>(
    new: &Band<Q>,
    old: &Band<Q>,
    instrument_res: &Interval<Exact>,
    serial_hull: &Interval<Exact>,
    covered_box: &SourceBox,
) -> Result<(), NarrowBreach> {
    if new.dim() != old.dim() {
        return Err(NarrowBreach::KindMismatch {
            new: Box::new(new.dim()),
            old: Box::new(old.dim()),
        });
    }
    let unit = Interval::new(int(-1), int(1)).expect("ordered");
    let mut covered = BTreeMap::new();
    for (id, iv) in covered_box.axes() {
        if !iv.within(&unit) {
            return Err(NarrowBreach::EscapesEnvelope { source: id.clone() });
        }
        covered.insert(id, iv);
    }
    let w_lo = radd(&lo(instrument_res.lo()), &lo(serial_hull.lo()));
    let w_hi = radd(&hi(instrument_res.hi()), &hi(serial_hull.hi()));
    let (pn, rn) = split(new, &covered);
    let (po, ro) = split(old, &covered);
    let (d0, e) = add_err(&new.nominal(), &-old.nominal());
    let rn = radd(&rn, &e);
    let (mut dmin, mut dmax) = (lo(&d0), hi(&d0));
    let zero = Exact::zero();
    let ids: std::collections::BTreeSet<&SourceId> = pn.keys().chain(po.keys()).collect();
    for id in ids {
        let a = pn.get(id).cloned().unwrap_or_else(Exact::zero);
        let b = po.get(id).cloned().unwrap_or_else(Exact::zero);
        let (dc, e) = add_err(&a, &-b);
        let iv = covered[id];
        let (x, y) = (mul(&dc, iv.lo()), mul(&dc, iv.hi()));
        let (cmin, cmax) = if x <= y { (x, y) } else { (y, x) };
        dmin = radd(&dmin, &rsub(&lo(&cmin), &e));
        dmax = radd(&dmax, &radd(&hi(&cmax), &e));
    }
    // lower: dmin - rn >= -ro + w_lo ; upper: dmax + rn <= ro + w_hi
    let low_gap = rsub(&rsub(&rsub(&dmin, &rn), &w_lo), &-ro.clone());
    if low_gap < zero {
        return Err(NarrowBreach::NotEnclosed {
            side: Side::Lo,
            by: -low_gap,
        });
    }
    let high_gap = rsub(&radd(&dmax, &rn), &radd(&ro, &w_hi));
    if high_gap > zero {
        return Err(NarrowBreach::NotEnclosed {
            side: Side::Hi,
            by: high_gap,
        });
    }
    Ok(())
}

/// `drift(a ..= b over boundary.life)`: a band whose one design source is the life axis
/// (`boundary/life`), so every drift reads the same life point: `mid(a) + rad(a) * e_life`
/// (linear over life; `life` is the axis span and is not otherwise read). `a` is in `unit`.
#[allow(clippy::needless_pass_by_value)] // the IC-BAND signature
pub fn drift<Q>(a: Interval<Exact>, life: &Interval<Exact>, unit: &Unit) -> Band<Q> {
    let _ = life;
    let (m, r) = mid_rad(&lo(a.lo()), &hi(a.hi()));
    let s = crate::Source::design_box(SourceId::new("boundary", "life"), r);
    Band::from_source(m, &s, unit)
}
