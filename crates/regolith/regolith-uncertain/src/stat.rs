//! Sources, correlation groups, `.stat(k sigma)` and `.q(p)` (lithos 4.4 Accessors).

use std::collections::BTreeMap;

use regolith_num::{Exact, Interval};

use crate::band::Coef;
use crate::elem::{abs, div, hi, int, lo, mul, radd, rsub, sqrt_enc};
use crate::{Band, BandError, Dist, Source, SourceId};

/// Sources whose lot is correlated (`correlated { a, b }`): their partials add before
/// squaring in `.stat`; `.wc` is unaffected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrelationGroup {
    members: Vec<SourceId>,
}

impl CorrelationGroup {
    /// The members, sorted.
    pub fn members(&self) -> &[SourceId] {
        &self.members
    }
}

/// One correlation group.
pub fn correlate(group: &[SourceId]) -> CorrelationGroup {
    let mut members = group.to_vec();
    members.sort();
    members.dedup();
    CorrelationGroup { members }
}

/// `SourceId -> Source` plus the correlation groups; one per compilation.
#[derive(Clone, Debug, Default)]
pub struct SourceTable {
    sources: BTreeMap<SourceId, Source>,
    groups: Vec<CorrelationGroup>,
}

impl SourceTable {
    /// An empty table.
    pub fn new() -> SourceTable {
        SourceTable::default()
    }

    /// Add or replace a source.
    pub fn insert(&mut self, s: Source) {
        self.sources.insert(s.id.clone(), s);
    }

    /// A source by id.
    pub fn get(&self, id: &SourceId) -> Option<&Source> {
        self.sources.get(id)
    }

    /// Record a correlation group.
    pub fn correlate(&mut self, g: CorrelationGroup) {
        self.groups.push(g);
    }

    fn group_of(&self, id: &SourceId) -> Option<usize> {
        self.groups.iter().position(|g| g.members.contains(id))
    }
}

/// `sigma_j / t_j` of a distribution as a rational enclosure.
fn sigma_factor(d: &Dist) -> (Exact, Exact) {
    match d {
        Dist::Norm { k } | Dist::LogNorm { k } => {
            let f = div(&Exact::one(), k);
            (f.clone(), f)
        }
        Dist::Uniform => {
            let (l, h) = sqrt_enc(&int(3));
            (div(&Exact::one(), &h), div(&Exact::one(), &l))
        }
        Dist::Trunc(inner, _) => sigma_factor(inner),
    }
}

fn mul_iv(a: &(Exact, Exact), k: &Exact) -> (Exact, Exact) {
    let (x, y) = (mul(&a.0, k), mul(&a.1, k));
    if x <= y { (x, y) } else { (y, x) }
}

fn sq_iv(a: &(Exact, Exact)) -> (Exact, Exact) {
    let zero = Exact::zero();
    let (l, h) = (lo(&a.0), hi(&a.1));
    if l >= zero {
        (mul(&l, &l), mul(&h, &h))
    } else if h <= zero {
        (mul(&h, &h), mul(&l, &l))
    } else {
        let m = abs(&l).max(abs(&h));
        (zero, mul(&m, &m))
    }
}

impl<Q> Band<Q> {
    fn tolerance_sources<'a>(
        &self,
        sources: &'a SourceTable,
    ) -> Result<Vec<(&SourceId, &Coef, &'a Source)>, BandError> {
        let mut out = Vec::new();
        for (id, t) in self.terms() {
            let s = sources
                .get(id)
                .ok_or_else(|| BandError::StatWithoutDistribution { source: id.clone() })?;
            if !s.bound_only && s.dist.is_none() {
                return Err(BandError::StatWithoutDistribution { source: id.clone() });
            }
            out.push((id, &t.deriv, s));
        }
        Ok(out)
    }

    /// The `at rss(k sigma)` band: `x0 +/- k * sqrt(sum_g (sum_{j in g} s_j sigma_j / t_j)^2)`
    /// over correlated groups (singletons for independent sources), summed with the interval
    /// of the bound-only terms. First order by definition: the fresh remainder is excluded
    /// (see [`Band::remainder`]). Rounded outward.
    ///
    /// # Errors
    /// `R25412 rss_confidence_missing` when `k_sigma` is `None`;
    /// `R25409 stat_without_distribution` when a tolerance source has no distribution;
    /// `R25411 ksigma_on_asymmetric` when a tolerance source is asymmetric.
    ///
    /// # Panics
    /// Never: the band ends are ordered.
    pub fn stat(
        &self,
        k_sigma: Option<&Exact>,
        sources: &SourceTable,
    ) -> Result<Interval<Exact>, BandError> {
        let k = k_sigma.ok_or(BandError::RssConfidenceMissing)?;
        let mut shift = Exact::zero();
        // group index (or a fresh singleton key) -> summed interval
        let mut sums: BTreeMap<(usize, usize), (Exact, Exact)> = BTreeMap::new();
        let n_groups = sources.groups.len();
        let mut single = 0usize;
        for (id, deriv, s) in self.tolerance_sources(sources)? {
            if s.bound_only {
                shift = radd(&shift, &deriv.radius());
                continue;
            }
            let d = s.dist.as_ref().expect("checked by tolerance_sources");
            if !d.symmetric() {
                return Err(BandError::KsigmaOnAsymmetric { source: id.clone() });
            }
            let f = sigma_factor(d);
            let comps: Vec<Exact> = match deriv {
                Coef::Box(a) => vec![a.clone()],
                Coef::Disc(u, v) => vec![u.clone(), v.clone()],
            };
            for (i, c) in comps.into_iter().enumerate() {
                let term = mul_iv(&f, &c);
                let key = match sources.group_of(id) {
                    Some(g) if i == 0 => (g, 0),
                    Some(g) => (g, 1),
                    None => {
                        single += 1;
                        (n_groups, single)
                    }
                };
                let e = sums.entry(key).or_insert((Exact::zero(), Exact::zero()));
                *e = (radd(&lo(&e.0), &lo(&term.0)), radd(&hi(&e.1), &hi(&term.1)));
            }
        }
        let total = sums
            .values()
            .map(sq_iv)
            .fold(Exact::zero(), |acc, (_, h)| radd(&acc, &h));
        let st = mul(&hi(&abs(k)), &sqrt_enc(&total).1);
        let wide = radd(&st, &shift);
        let (l, h) = (rsub(&lo(&self.x0), &wide), radd(&hi(&self.x0), &wide));
        Ok(Interval::new(l, h).expect("ordered"))
    }

    /// `.q(p)`: the `p` quantile. The quantile functions enter the numeric profile at
    /// toolchain 0.2 (lithos 4.7), so in 0.1 every inline quantile is refused and the value
    /// reads a `feldspar-stats` carry.
    ///
    /// # Errors
    /// `R25409 stat_without_distribution` when a source has no distribution; otherwise
    /// `QuantileNotInProfile`.
    pub fn q(&self, _p: Exact, sources: &SourceTable) -> Result<Interval<Exact>, BandError> {
        self.tolerance_sources(sources)?;
        Err(BandError::QuantileNotInProfile)
    }
}
