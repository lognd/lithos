//! `regolith-units` (layer L1): dimension vectors, the unit table, prefixes, affine temperature, the kind lattice.
//!
//! Specified by lithos 4.3, 14.4 (interface contract IC-UNITS, task T02) and CANON K22. The one
//! table is `data/units.toml` plus product fragments, merged by [`UnitTable::load`]. Not here yet:
//! log views (`.db`), `.tangential(r)`, `.to(kind, method)` and extensible bases.

mod table;

use std::fmt;

use regolith_num::Exact;

pub use table::{TableError, UnitTable};

/// The dimension bases: 7 SI, the angle, and the count bases (lithos 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Base {
    /// Metre.
    M,
    /// Kilogram.
    Kg,
    /// Second.
    S,
    /// Ampere.
    A,
    /// Kelvin.
    K,
    /// Mole.
    Mol,
    /// Candela.
    Cd,
    /// Radian: `Hz` has angle exponent 0, `rad/s` has +1.
    Rad,
    /// Sample.
    Sa,
    /// Count.
    Count,
    /// Cycles.
    Cycles,
    /// Logic levels.
    Levels,
    /// Bit.
    Bit,
    /// Operation.
    Op,
}

/// Number of bases.
pub const N_BASES: usize = 14;

const BASES: [(Base, &str); N_BASES] = [
    (Base::M, "m"),
    (Base::Kg, "kg"),
    (Base::S, "s"),
    (Base::A, "A"),
    (Base::K, "K"),
    (Base::Mol, "mol"),
    (Base::Cd, "cd"),
    (Base::Rad, "rad"),
    (Base::Sa, "Sa"),
    (Base::Count, "count"),
    (Base::Cycles, "cycles"),
    (Base::Levels, "levels"),
    (Base::Bit, "bit"),
    (Base::Op, "op"),
];

impl Base {
    fn from_name(s: &str) -> Option<Base> {
        BASES.iter().find(|(_, n)| *n == s).map(|(b, _)| *b)
    }
}

/// A dimension: one rational exponent per base, each `(num, den)` in lowest terms, `den > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dim {
    exp: [(i32, i32); N_BASES],
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn norm(n: i64, d: i64) -> Option<(i32, i32)> {
    if n == 0 {
        return Some((0, 1));
    }
    let g = gcd(n, d);
    let s = if d < 0 { -1 } else { 1 };
    Some((
        i32::try_from(s * n / g).ok()?,
        i32::try_from(s * d / g).ok()?,
    ))
}

impl Dim {
    /// The empty dimension.
    pub fn dimensionless() -> Dim {
        Dim {
            exp: [(0, 1); N_BASES],
        }
    }

    /// One base to the first power.
    pub fn base(b: Base) -> Dim {
        let mut d = Dim::dimensionless();
        d.exp[b as usize] = (1, 1);
        d
    }

    /// The exponent of `b` as `(num, den)`, lowest terms.
    pub fn exponent(&self, b: Base) -> (i32, i32) {
        self.exp[b as usize]
    }

    /// Whether every exponent is zero.
    pub fn is_dimensionless(&self) -> bool {
        self.exp.iter().all(|e| e.0 == 0)
    }

    fn combine(&self, o: &Dim, sign: i64) -> Option<Dim> {
        let mut out = Dim::dimensionless();
        for i in 0..N_BASES {
            let (a, b) = (self.exp[i], o.exp[i]);
            let n = i64::from(a.0) * i64::from(b.1) + sign * i64::from(b.0) * i64::from(a.1);
            out.exp[i] = norm(n, i64::from(a.1) * i64::from(b.1))?;
        }
        Some(out)
    }

    /// The dimension of a product: exponents add. `None` when an exponent overflows `i32`.
    #[must_use]
    pub fn mul(&self, o: &Dim) -> Option<Dim> {
        self.combine(o, 1)
    }

    /// The dimension of a quotient: exponents subtract. `None` when an exponent overflows `i32`.
    #[must_use]
    pub fn div(&self, o: &Dim) -> Option<Dim> {
        self.combine(o, -1)
    }

    /// The dimension raised to the rational power `p/q`. `None` when `q == 0` or an exponent
    /// overflows `i32`.
    #[must_use]
    pub fn pow(&self, p: i32, q: i32) -> Option<Dim> {
        if q == 0 {
            return None;
        }
        let mut out = Dim::dimensionless();
        for i in 0..N_BASES {
            let (a, b) = self.exp[i];
            out.exp[i] = norm(i64::from(a) * i64::from(p), i64::from(b) * i64::from(q))?;
        }
        Some(out)
    }

    /// Equal on every base but the angle.
    fn eq_but_angle(&self, o: &Dim) -> bool {
        (0..N_BASES).all(|i| i == Base::Rad as usize || self.exp[i] == o.exp[i])
    }
}

/// A quantity kind; [`UnitTable::kind_free`] is the kind of a kind-free unit (`V`, a compound).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindId(u32);

/// A kind operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Op {
    /// `+`.
    Add,
    /// `-`.
    Sub,
    /// `*`.
    Mul,
    /// `/`.
    Div,
}

/// A resolved unit: value in base units = magnitude * `scale` + `offset`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    symbol: String,
    dim: Dim,
    scale: Exact,
    offset: Option<Exact>,
    kind: KindId,
}

impl Unit {
    /// The text it was parsed from.
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    /// Its dimension.
    pub fn dim(&self) -> Dim {
        self.dim
    }

    /// Its exact scale to base units.
    pub fn scale(&self) -> &Exact {
        &self.scale
    }

    /// The affine offset of an absolute temperature unit (`degC`).
    pub fn offset(&self) -> Option<&Exact> {
        self.offset.as_ref()
    }

    /// Its kind.
    pub fn kind(&self) -> KindId {
        self.kind
    }
}

/// An exact magnitude in a unit, with its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    mag: Exact,
    unit: Unit,
    kind: KindId,
}

impl Quantity {
    /// `mag` of `unit`, of the unit's kind.
    pub fn new(mag: Exact, unit: Unit) -> Quantity {
        let kind = unit.kind;
        Quantity { mag, unit, kind }
    }

    /// The magnitude.
    pub fn mag(&self) -> &Exact {
        &self.mag
    }

    /// The unit.
    pub fn unit(&self) -> &Unit {
        &self.unit
    }

    /// The kind.
    pub fn kind(&self) -> KindId {
        self.kind
    }
}

/// A unit or kind refusal; [`UnitError::code`] is the diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitError {
    /// The text does not resolve to a unit (unknown symbol, malformed expression, inexact scale).
    Unknown(String),
    /// Unequal dimension, unequal kind, or a missing kind-op row.
    KindMismatch(String),
    /// Dimensions differ only in the angle exponent.
    AngleExponentMismatch(String),
    /// An absolute (`degC`) scaled, or added to an absolute.
    AbsoluteInDeltaPosition(String),
}

impl UnitError {
    /// The diagnostic code and slug.
    pub fn code(&self) -> &'static str {
        match self {
            UnitError::Unknown(_) => "R25313 unit_unknown",
            UnitError::KindMismatch(_) => "R25301 kind_mismatch",
            UnitError::AngleExponentMismatch(_) => "R25314 angle_exponent_mismatch",
            UnitError::AbsoluteInDeltaPosition(_) => "R25303 absolute_in_delta_position",
        }
    }
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (UnitError::Unknown(m)
        | UnitError::KindMismatch(m)
        | UnitError::AngleExponentMismatch(m)
        | UnitError::AbsoluteInDeltaPosition(m)) = self;
        write!(f, "{}: {m}", self.code())
    }
}

impl std::error::Error for UnitError {}
