//! Quantile functions of the distribution set (lithos 4.4, 4.7). Profile v1 carries `uniform`
//! (exact) and `trunc` over `uniform`; the `norm` and `lognorm` quantiles enter the profile only
//! when their member passes the bit-identity gate (toolchain 0.2).

use regolith_num::{Exact, Interval};
use regolith_uncertain::Dist;

use crate::ProfileError;

/// The support of a uniform distribution in normalised source units, or `None` when the
/// distribution is not uniform-based.
fn uniform_support(d: &Dist) -> Result<Option<(Exact, Exact)>, ProfileError> {
    match d {
        Dist::Uniform => Ok(Some((Exact::from_int(-1), Exact::one()))),
        Dist::Trunc(inner, iv) => {
            let Some((lo, hi)) = uniform_support(inner)? else {
                return Ok(None);
            };
            let lo = lo.max(iv.lo().clone());
            let hi = hi.min(iv.hi().clone());
            if lo > hi {
                return Err(ProfileError::TableShape("truncation leaves no support"));
            }
            Ok(Some((lo, hi)))
        }
        Dist::Norm { .. } | Dist::LogNorm { .. } => Ok(None),
    }
}

/// The quantile at probability `p` of `dist`, in normalised source units (`-1..=1` is the
/// bound). A uniform-based quantile is exact (a point).
///
/// # Errors
/// `ProfileError::ProbabilityOutOfRange` for `p` outside `0..=1`;
/// `ProfileError::NotInProfile("quantile")` for `norm`, `lognorm` and a truncation of either;
/// `ProfileError::MixedPiPowers` when the support ends and `p` do not combine exactly.
#[allow(clippy::needless_pass_by_value)] // IC-PROFILE fixes `p: Exact` by value
pub fn quantile(dist: &Dist, p: Exact) -> Result<Interval<Exact>, ProfileError> {
    if p.signum() < 0 || p > Exact::one() {
        return Err(ProfileError::ProbabilityOutOfRange);
    }
    let Some((lo, hi)) = uniform_support(dist)? else {
        return Err(ProfileError::NotInProfile("quantile"));
    };
    let x = hi
        .checked_sub(&lo)
        .and_then(|w| w.checked_mul(&p))
        .and_then(|d| lo.checked_add(&d))
        .map_err(|_| ProfileError::MixedPiPowers)?;
    Ok(Interval::point(x))
}
