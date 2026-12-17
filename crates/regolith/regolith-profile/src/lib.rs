//! `regolith-profile` (layer L4): the numeric profile v1 -- pinned routines, their constants,
//! `fp_env` validation and the profile version value `PROFILE`.
//!
//! Specified by lithos 4.7 and 4.10 (interface contract IC-PROFILE, task T11a). Every member
//! computes in exact rationals and dyadics (`regolith-num`); no member calls a platform `libm`
//! or uses `f32`/`f64`, so the output bytes are the same on every host. Changing any constant
//! or member is a new `PROFILE` string (CANON K72).

// Arithmetic code names its values as the math does (a, b, m, p, q, ...).
#![allow(clippy::many_single_char_names)]

mod bisect;
mod constants;
mod expm;
mod fp_env;
mod interp;
mod quantile;
mod rnd;

use std::fmt;

pub use bisect::{IntervalFn, bisect_monotone};
pub use constants::{Precondition, ProfileConstants, RoundingRule, constants};
pub use expm::{expm_squarings, expm_van_loan, pade_13_coefficients};
pub use fp_env::{FpEnv, FpRounding, MissingField, Toggle, validate_fp_env};
pub use interp::{Bound, Method, Table, interpolate};
pub use quantile::quantile;
pub use regolith_structured::Mat;

/// A numeric profile version: the exact bytes that enter every `request_hash` (N14-L220).
///
/// IC-PROFILE names this type `regolith_hash::ProfileVersion`; `regolith-hash` does not define
/// it yet, so it lives here until it moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProfileVersion(pub &'static str);

impl ProfileVersion {
    /// The hashed spelling, `regolith-profile 1`.
    pub fn as_str(&self) -> &'static str {
        self.0
    }

    /// The short form a record, report line or producer request prints: the text after
    /// `regolith-profile `, prefixed `v` (N14-L220).
    pub fn short(&self) -> String {
        let n = self.0.strip_prefix("regolith-profile ").unwrap_or(self.0);
        format!("v{n}")
    }
}

impl fmt::Display for ProfileVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The profile this kernel carries (lithos 4.7; IC-PROFILE).
pub const PROFILE: ProfileVersion = ProfileVersion("regolith-profile 1");

/// Every profile version this kernel carries.
pub const SUPPORTED: &[ProfileVersion] = &[PROFILE];

/// Read a profile version in its hashed or short spelling.
///
/// # Errors
/// `ProfileError::VersionUnsupported` (`R00807 profile_version_unsupported` at the caller) for
/// any version this kernel does not carry.
pub fn profile_from_str(s: &str) -> Result<ProfileVersion, ProfileError> {
    SUPPORTED
        .iter()
        .find(|v| v.0 == s || v.short() == s)
        .copied()
        .ok_or_else(|| ProfileError::VersionUnsupported(s.to_owned()))
}

/// Refusals of the profile members.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// A profile version this kernel does not carry (`R00807 profile_version_unsupported`).
    VersionUnsupported(String),
    /// The routine is not a member of profile v1 (it is a producer); carries the member name.
    NotInProfile(&'static str),
    /// A probability outside `0..=1`.
    ProbabilityOutOfRange,
    /// The residual has the same strict sign at both ends of the bracket.
    NotBracketed,
    /// Two values with different pi powers met in a sum (no exact result).
    MixedPiPowers,
    /// A table without a declared derivative or Lipschitz bound is not admitted.
    BoundMissing,
    /// The table data contradict its declared bound.
    BoundViolated,
    /// The argument lies outside the table's knots.
    OutOfDomain,
    /// A malformed table; carries the reason.
    TableShape(&'static str),
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::VersionUnsupported(v) => {
                write!(f, "R00807 profile_version_unsupported: {v:?}")
            }
            ProfileError::NotInProfile(m) => write!(f, "{m} is not a member of profile v1"),
            ProfileError::ProbabilityOutOfRange => f.write_str("probability outside 0..=1"),
            ProfileError::NotBracketed => f.write_str("residual does not change sign"),
            ProfileError::MixedPiPowers => f.write_str("mixed pi powers are not exact"),
            ProfileError::BoundMissing => {
                f.write_str("table has no declared derivative or Lipschitz bound")
            }
            ProfileError::BoundViolated => f.write_str("table data contradict the declared bound"),
            ProfileError::OutOfDomain => f.write_str("argument outside the table"),
            ProfileError::TableShape(r) => write!(f, "malformed table: {r}"),
        }
    }
}

impl std::error::Error for ProfileError {}
