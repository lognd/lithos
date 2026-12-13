//! Profile v1 constants, read once from `data/profile_v1.toml` (lithos 4.7).

use std::sync::OnceLock;

use regolith_num::{Exact, Interval};

use crate::{PROFILE, ProfileVersion};

const DATA: &str = include_str!("../data/profile_v1.toml");

/// `interval_solve_precondition`: how the interval linear solve preconditions (CANON K72).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Precondition {
    /// Multiply by the inverse of the midpoint matrix.
    InverseMidpoint,
}

/// `rc_bound_rounding`: the rounding direction of fluorite RC bounds (CANON K72).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingRule {
    /// Round every bound away from the enclosed value.
    Outward,
}

/// Every field of `data/profile_v1.toml` (lithos 4.7, Profile v1 constants). Kernel
/// constants fix how a routine computes, never a value of the world.
#[derive(Clone, Debug)]
pub struct ProfileConstants {
    /// The profile the file belongs to.
    pub profile: ProfileVersion,
    /// Mantissa bits of each dyadic endpoint, for every member.
    pub dyadic_precision_bits: u32,
    /// Krawczyk iterations of the interval linear solve, run in full.
    pub krawczyk_iterations: u32,
    /// Preconditioner of the interval linear solve.
    pub interval_solve_precondition: Precondition,
    /// Bisection steps of the fluorite single-cycle operating point.
    pub op_point_split: u32,
    /// Bisection steps of the Colebrook root.
    pub colebrook_split: u32,
    /// Fluorite property narrowing passes.
    pub narrowing_passes: u32,
    /// Fluorite merge hull: most lower-edge combinations.
    pub lower_edge_combos_max: u32,
    /// Mantissa bits of a min-range affine slope.
    pub affine_slope_bits: u32,
    /// Working mantissa bits of the elementary enclosures, tried in order.
    pub elementary_work_bits: Vec<u32>,
    /// Rounding of fluorite RC bounds.
    pub rc_bound_rounding: RoundingRule,
    /// Fluorite transition Reynolds band.
    pub transition_re: Interval<Exact>,
    /// Pade order of the matrix exponential.
    pub pade_order: u32,
    /// `theta_13` of the squaring count.
    pub theta_13: Exact,
}

/// The profile v1 constants (one static, parsed on first use).
///
/// # Panics
/// Only if the compiled-in data file is malformed, which the crate's tests exclude.
pub fn constants() -> &'static ProfileConstants {
    static C: OnceLock<ProfileConstants> = OnceLock::new();
    C.get_or_init(|| parse(DATA).expect("data/profile_v1.toml is well formed"))
}

fn parse(text: &str) -> Result<ProfileConstants, String> {
    const KEYS: [&str; 14] = [
        "profile",
        "dyadic_precision_bits",
        "krawczyk_iterations",
        "interval_solve_precondition",
        "op_point_split",
        "colebrook_split",
        "narrowing_passes",
        "lower_edge_combos_max",
        "affine_slope_bits",
        "elementary_work_bits",
        "rc_bound_rounding",
        "transition_re",
        "pade_order",
        "theta_13",
    ];
    let doc: toml::Table = text.parse().map_err(|e| format!("{e}"))?;
    if let Some(k) = doc.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("unknown key {k}"));
    }
    let get = |k: &str| doc.get(k).ok_or_else(|| format!("missing key {k}"));
    let u = |k: &str| -> Result<u32, String> {
        get(k)?
            .as_integer()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or_else(|| format!("{k}: not a u32"))
    };
    let s = |k: &str| -> Result<String, String> {
        get(k)?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{k}: not a string"))
    };
    let cn = |v: &toml::Value| -> Result<Exact, String> {
        v.as_str()
            .and_then(|t| Exact::from_canonical(t).ok())
            .ok_or_else(|| format!("not a CN number: {v:?}"))
    };
    if s("profile")? != PROFILE.as_str() {
        return Err("profile mismatch".to_owned());
    }
    let precondition = match s("interval_solve_precondition")?.as_str() {
        "inverse_midpoint" => Precondition::InverseMidpoint,
        o => return Err(format!("interval_solve_precondition: {o}")),
    };
    let rc = match s("rc_bound_rounding")?.as_str() {
        "outward" => RoundingRule::Outward,
        o => return Err(format!("rc_bound_rounding: {o}")),
    };
    let work = get("elementary_work_bits")?
        .as_array()
        .ok_or("elementary_work_bits: not an array")?
        .iter()
        .map(|v| {
            v.as_integer()
                .and_then(|x| u32::try_from(x).ok())
                .ok_or_else(|| "elementary_work_bits: not a u32".to_owned())
        })
        .collect::<Result<Vec<u32>, String>>()?;
    let re = get("transition_re")?
        .as_array()
        .ok_or("transition_re: not an array")?;
    let [re_lo, re_hi] = re.as_slice() else {
        return Err("transition_re: two ends".to_owned());
    };
    let transition_re = Interval::new(cn(re_lo)?, cn(re_hi)?).map_err(|e| format!("{e}"))?;
    Ok(ProfileConstants {
        profile: PROFILE,
        dyadic_precision_bits: u("dyadic_precision_bits")?,
        krawczyk_iterations: u("krawczyk_iterations")?,
        interval_solve_precondition: precondition,
        op_point_split: u("op_point_split")?,
        colebrook_split: u("colebrook_split")?,
        narrowing_passes: u("narrowing_passes")?,
        lower_edge_combos_max: u("lower_edge_combos_max")?,
        affine_slope_bits: u("affine_slope_bits")?,
        elementary_work_bits: work,
        rc_bound_rounding: rc,
        transition_re,
        pade_order: u("pade_order")?,
        theta_13: cn(get("theta_13")?)?,
    })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn unknown_and_missing_keys_refused() {
        assert!(parse(&format!("{}\nextra = 1\n", super::DATA)).is_err());
        assert!(parse(&super::DATA.replace("pade_order = 13\n", "")).is_err());
        assert!(parse(&super::DATA.replace("\"5.37\"", "\"5.370\"")).is_err());
    }
}
