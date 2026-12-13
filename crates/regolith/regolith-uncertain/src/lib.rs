//! `regolith-uncertain` (layer L2): `Band<Q>` affine forms, propagation, accessors, the K5 E1 narrowing predicate, the K35 coefficient.
//!
//! Specified by lithos 4.4 and 4.10 (interface contract IC-BAND, task T03); the affine forms are
//! the numeric profile's (4.7). Toolchain 0.1.
//!
//! A `Band<Q>` is `x0 + sum_k a_k * e_k + r * e_fresh` in the coherent SI unit of its runtime dimension
//! ([`Band::dim`]). `x0` and every `a_k` are exact; `r >= 0` is the fresh remainder. Constructors take
//! a [`regolith_units::Unit`] and convert into SI exactly (scale, and the offset of an absolute
//! temperature). `Q` is a type marker; the dimension is checked at run time: a sum, a difference,
//! `max`, `min` or a narrowing over unequal dimensions is `R25301 kind_mismatch`
//! (`R25314 angle_exponent_mismatch` when only the angle exponent differs). Containment is the one
//! correctness property: for every point of the source box the value lies inside `wc()`.

// Arithmetic code names its values as the math does (x0, a, b, s, z, ...).
#![allow(clippy::many_single_char_names)]

mod band;
mod elem;
mod expr;
mod narrow;
mod stat;

use std::fmt;

use regolith_num::{Exact, Interval};
use regolith_units::{Base, Dim};

pub use band::Band;
pub use expr::{BandExpr, compare, compare_within};
pub use narrow::{NarrowBreach, Side, SourceBox, drift, narrows_ok};
pub use stat::{CorrelationGroup, SourceTable, correlate};

/// A source's identity: (instance path of the object carrying the value, declaring site).
/// Two instances of one facet are two sources (lithos 4.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId {
    instance: String,
    site: String,
}

impl SourceId {
    /// The identity `(instance, site)`.
    pub fn new(instance: &str, site: &str) -> SourceId {
        SourceId {
            instance: instance.to_owned(),
            site: site.to_owned(),
        }
    }

    /// The instance path.
    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// The declaring site.
    pub fn site(&self) -> &str {
        &self.site
    }
}

/// The domain of a source variable (lithos 4.4 source table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceForm {
    /// `e_k` in `-1..=1`.
    Box,
    /// `(u, v)` with `u^2 + v^2 <= 1`.
    Disc,
    /// One new variable with no identity (an authored interval or an enclosure).
    Fresh,
}

/// What a point of the source's domain is (lithos 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceClass {
    /// Every point is a case the claim must hold at; a violating point refutes.
    Design,
    /// Bounds one unknown value; its points are never a witness.
    Enclosure,
}

/// The closed distribution set (lithos 4.4, 4.7). Every distribution is truncated at the
/// written bound, so declaring one never changes `.wc`.
#[derive(Clone, Debug)]
pub enum Dist {
    /// Gaussian with `sigma = t / k`.
    Norm {
        /// The `k` of `norm(k sigma)`.
        k: Exact,
    },
    /// Lognormal in the log of the value (asymmetric).
    LogNorm {
        /// The `k` of `lognorm(k sigma)`.
        k: Exact,
    },
    /// Uniform over the written bound.
    Uniform,
    /// A distribution truncated to a narrower interval inside the bound, in normalised
    /// source units (`-1..=1` is the bound); symmetric when the interval is centred.
    Trunc(Box<Dist>, Interval<Exact>),
}

impl Dist {
    pub(crate) fn symmetric(&self) -> bool {
        match self {
            Dist::Norm { .. } | Dist::Uniform => true,
            Dist::LogNorm { .. } => false,
            Dist::Trunc(inner, iv) => inner.symmetric() && *iv.lo() == -iv.hi().clone(),
        }
    }
}

/// A source: identity, form, class, bound `t_k` and an optional distribution.
#[derive(Clone, Debug)]
pub struct Source {
    /// Identity.
    pub id: SourceId,
    /// Domain form.
    pub form: SourceForm,
    /// Design or enclosure.
    pub class: SourceClass,
    /// The bound `t_k` (the coefficient of a box band built by [`Band::from_source`]).
    pub bound: Exact,
    /// The distribution, if declared.
    pub dist: Option<Dist>,
    /// A bound-only term (a material-row interval, an operating-point set): not a tolerance
    /// source, enters `at rss` as an interval shift and never raises
    /// `R25409 stat_without_distribution` (lithos 4.4, Bound-only terms).
    pub bound_only: bool,
}

impl Source {
    fn make(id: SourceId, form: SourceForm, class: SourceClass, bound: Exact) -> Source {
        Source {
            id,
            form,
            class,
            bound,
            dist: None,
            bound_only: false,
        }
    }

    /// A design box source `e in -1..=1` with bound `t`.
    pub fn design_box(id: SourceId, bound: Exact) -> Source {
        Source::make(id, SourceForm::Box, SourceClass::Design, bound)
    }

    /// A design disc source (positional tolerance, radial runout).
    pub fn design_disc(id: SourceId, bound: Exact) -> Source {
        Source::make(id, SourceForm::Disc, SourceClass::Design, bound)
    }

    /// A fresh authored interval (design). The caller gives each read its own id: it has no
    /// identity, so two reads never share one.
    pub fn authored(id: SourceId, bound: Exact) -> Source {
        Source::make(id, SourceForm::Fresh, SourceClass::Design, bound)
    }

    /// A fresh enclosure (enters the remainder; never a witness).
    pub fn enclosure(id: SourceId, bound: Exact) -> Source {
        Source::make(id, SourceForm::Fresh, SourceClass::Enclosure, bound)
    }

    /// The same source with a distribution.
    #[must_use]
    pub fn with_dist(mut self, d: Dist) -> Source {
        self.dist = Some(d);
        self
    }

    /// The same source marked bound-only.
    #[must_use]
    pub fn bound_only(mut self) -> Source {
        self.bound_only = true;
        self
    }
}

/// Comparison operators of `at wc` (lithos 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpOp {
    /// `<=`.
    Le,
    /// `<`.
    Lt,
    /// `>=`.
    Ge,
    /// `>`.
    Gt,
}

/// The outcome of a comparison at `at wc` (lithos 4.4; `Proof@1.outcome`, CANON K8).
#[derive(Clone, Debug)]
pub enum Verdict {
    /// Every point of the box satisfies the claim.
    Proved,
    /// The witness point refutes: each design source and its value at the point (a disc
    /// source is listed twice, `u` then `v`), and the witness value.
    Refuted {
        /// The witness point.
        point: Vec<(SourceId, Exact)>,
        /// The witness value `V(p).lo` or `V(p).hi`.
        value: Exact,
    },
    /// Neither: the straddling `wc` interval.
    Unproved(Interval<Exact>),
}

/// The engine's own elementary functions (lithos 4.10); nothing here calls `regolith-sym`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElemFn {
    /// `1/x`.
    Recip,
    /// `sqrt(x)`.
    Sqrt,
    /// `exp(x)`.
    Exp,
    /// `ln(x)`.
    Ln,
    /// `sin(x)`, range form.
    Sin,
    /// `cos(x)`, range form.
    Cos,
    /// `atan(x)`: not inline in profile v1 (lithos 4.7); always refused.
    Atan,
    /// `abs(x)`, a kink.
    Abs,
    /// `x^n`: the left fold of `*`; a negative `n` is the reciprocal of `x^-n`.
    Pow(i32),
}

impl ElemFn {
    pub(crate) fn name(self) -> &'static str {
        match self {
            ElemFn::Recip => "recip",
            ElemFn::Sqrt => "sqrt",
            ElemFn::Exp => "exp",
            ElemFn::Ln => "ln",
            ElemFn::Sin => "sin",
            ElemFn::Cos => "cos",
            ElemFn::Atan => "atan",
            ElemFn::Abs => "abs",
            ElemFn::Pow(_) => "pow",
        }
    }
}

/// A kink: a point inside a source's range where the operation changes branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kink {
    /// The operation (`abs`, `max`, `min`).
    pub op: &'static str,
    /// The sources that reach it.
    pub sources: Vec<SourceId>,
}

/// Which coordinate of a source a sensitivity is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Axis {
    /// A box (or authored) source.
    Box,
    /// The `u` coordinate of a disc.
    U,
    /// The `v` coordinate of a disc.
    V,
}

/// One row of `.sens`: `s_k = (dy/dx_k) * t_k` from the sensitivity (dual-number) pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sens {
    /// The source.
    pub source: SourceId,
    /// The coordinate.
    pub axis: Axis,
    /// `s_k` in the band's unit.
    pub s: Exact,
}

/// Refusals of the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BandError {
    /// A partial operation whose operand band leaves its domain.
    OperandOutsideDomain {
        /// The operation.
        op: &'static str,
    },
    /// The function has no affine form in the profile (it reads a `derived` carry).
    NotInline {
        /// The operation.
        op: &'static str,
    },
    /// The operand is beyond the range the engine encloses (`exp` of `|x| > 2^10`).
    OutOfRange {
        /// The operation.
        op: &'static str,
    },
    /// A tolerance source has no distribution (or is not in the table).
    StatWithoutDistribution {
        /// The source.
        source: SourceId,
    },
    /// `.stat(k sigma)` over an asymmetric source.
    KsigmaOnAsymmetric {
        /// The source.
        source: SourceId,
    },
    /// `k sigma` missing.
    RssConfidenceMissing,
    /// `.q(p)`: the `norm`, `lognorm` and `trunc` quantiles are not profile members before
    /// toolchain 0.2 (lithos 4.7); the value reads a `feldspar-stats` carry.
    QuantileNotInProfile,
    /// Unequal dimensions in a sum, a difference, `max`, `min`, or a transcendental operand
    /// that is not dimensionless (an angle for `sin`, `cos`).
    KindMismatch {
        /// The operation.
        op: &'static str,
        /// The left (or only) operand's dimension.
        left: Box<Dim>,
        /// The right operand's dimension, or the one expected.
        right: Box<Dim>,
    },
    /// Dimensions that differ only in the angle exponent (`rad/s` against `Hz`).
    AngleExponentMismatch {
        /// The operation.
        op: &'static str,
        /// The left operand's dimension.
        left: Box<Dim>,
        /// The right operand's dimension.
        right: Box<Dim>,
    },
    /// A dimension exponent overflowed `i32`.
    DimOverflow {
        /// The operation.
        op: &'static str,
    },
}

impl BandError {
    /// The diagnostic code and name, where the registry has one.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            BandError::OperandOutsideDomain { .. } => Some("R25414 operand_outside_domain"),
            BandError::StatWithoutDistribution { .. } => Some("R25409 stat_without_distribution"),
            BandError::KsigmaOnAsymmetric { .. } => Some("R25411 ksigma_on_asymmetric"),
            BandError::RssConfidenceMissing => Some("R25412 rss_confidence_missing"),
            BandError::KindMismatch { .. } => Some("R25301 kind_mismatch"),
            BandError::AngleExponentMismatch { .. } => Some("R25314 angle_exponent_mismatch"),
            BandError::NotInline { .. }
            | BandError::OutOfRange { .. }
            | BandError::QuantileNotInProfile
            | BandError::DimOverflow { .. } => None,
        }
    }
}

impl fmt::Display for BandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BandError::OperandOutsideDomain { op } => {
                write!(f, "R25414 operand_outside_domain: operand of {op} leaves its domain")
            }
            BandError::NotInline { op } => write!(f, "{op} is not inline in the numeric profile"),
            BandError::OutOfRange { op } => write!(f, "operand of {op} is beyond the enclosed range"),
            BandError::StatWithoutDistribution { source } => write!(
                f,
                "R25409 stat_without_distribution: {}/{} has no distribution",
                source.instance, source.site
            ),
            BandError::KsigmaOnAsymmetric { source } => write!(
                f,
                "R25411 ksigma_on_asymmetric: {}/{} is asymmetric; use a quantile, for example .q(99.87%)",
                source.instance, source.site
            ),
            BandError::RssConfidenceMissing => f.write_str("R25412 rss_confidence_missing"),
            BandError::QuantileNotInProfile => {
                f.write_str("quantile is not a profile member before toolchain 0.2; read a feldspar-stats carry")
            }
            BandError::KindMismatch { op, left, right } => write!(
                f,
                "R25301 kind_mismatch: {op} over dimension {} and dimension {}",
                dim_text(left),
                dim_text(right)
            ),
            BandError::AngleExponentMismatch { op, left, right } => write!(
                f,
                "R25314 angle_exponent_mismatch: {op} over dimension {} and dimension {}",
                dim_text(left),
                dim_text(right)
            ),
            BandError::DimOverflow { op } => write!(f, "{op}: a dimension exponent overflows"),
        }
    }
}

impl std::error::Error for BandError {}

const BASES: [Base; regolith_units::N_BASES] = [
    Base::M,
    Base::Kg,
    Base::S,
    Base::A,
    Base::K,
    Base::Mol,
    Base::Cd,
    Base::Rad,
    Base::Sa,
    Base::Count,
    Base::Cycles,
    Base::Levels,
    Base::Bit,
    Base::Op,
];

/// The exponent vector of `d`, nonzero bases only (`[1]` when dimensionless; decision Q286).
pub(crate) fn dim_text(d: &Dim) -> String {
    let parts: Vec<String> = BASES
        .iter()
        .filter_map(|b| match d.exponent(*b) {
            (0, _) => None,
            (n, 1) => Some(format!("{b:?}^{n}")),
            (n, q) => Some(format!("{b:?}^({n}/{q})")),
        })
        .collect();
    if parts.is_empty() {
        "[1]".to_owned()
    } else {
        format!("[{}]", parts.join(" "))
    }
}

/// `Ok` when `a == b`; otherwise `R25314 angle_exponent_mismatch` when the two differ only in the
/// angle exponent, else `R25301 kind_mismatch`.
pub(crate) fn same_dim(op: &'static str, a: Dim, b: Dim) -> Result<(), BandError> {
    if a == b {
        return Ok(());
    }
    let angle_only = a.div(&b).is_some_and(|q| {
        let (n, d) = q.exponent(Base::Rad);
        Dim::base(Base::Rad).pow(n, d) == Some(q)
    });
    Err(if angle_only {
        BandError::AngleExponentMismatch {
            op,
            left: Box::new(a),
            right: Box::new(b),
        }
    } else {
        BandError::KindMismatch {
            op,
            left: Box::new(a),
            right: Box::new(b),
        }
    })
}
