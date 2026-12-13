//! Profile v1 constants and the version value (lithos 4.7, N14-L220).

use regolith_num::Exact;
use regolith_profile::{
    PROFILE, Precondition, ProfileError, ProfileVersion, RoundingRule, constants, profile_from_str,
};

#[test]
fn profile_version_bytes_and_short_form() {
    assert_eq!(PROFILE.0, "regolith-profile 1");
    assert_eq!(PROFILE.as_str(), "regolith-profile 1");
    assert_eq!(PROFILE.short(), "v1");
}

#[test]
fn profile_from_str_accepts_both_spellings_only_for_v1() {
    assert_eq!(profile_from_str("regolith-profile 1"), Ok(PROFILE));
    assert_eq!(profile_from_str("v1"), Ok(PROFILE));
    for bad in ["regolith-profile 2", "v2", "", "regolith-profile  1", "V1"] {
        assert_eq!(
            profile_from_str(bad),
            Err(ProfileError::VersionUnsupported(bad.to_owned())),
            "{bad:?}"
        );
    }
    let e = profile_from_str("v9").unwrap_err();
    assert!(e.to_string().contains("R00807 profile_version_unsupported"));
}

#[test]
fn constants_are_the_spec_table() {
    let c = constants();
    assert_eq!(c.profile, PROFILE);
    assert_eq!(c.dyadic_precision_bits, 256);
    assert_eq!(c.krawczyk_iterations, 16);
    assert_eq!(c.interval_solve_precondition, Precondition::InverseMidpoint);
    assert_eq!(c.op_point_split, 64);
    assert_eq!(c.colebrook_split, 64);
    assert_eq!(c.narrowing_passes, 2);
    assert_eq!(c.lower_edge_combos_max, 8);
    assert_eq!(c.affine_slope_bits, 64);
    assert_eq!(c.elementary_work_bits, vec![320, 512, 1024, 2048]);
    assert_eq!(c.rc_bound_rounding, RoundingRule::Outward);
    assert_eq!(*c.transition_re.lo(), Exact::from_int(2300));
    assert_eq!(*c.transition_re.hi(), Exact::from_int(4000));
    assert_eq!(c.pade_order, 13);
    assert_eq!(c.theta_13, Exact::ratio(537, 100).unwrap());
}

#[test]
fn constants_is_one_static() {
    assert!(std::ptr::eq(constants(), constants()));
}

#[test]
fn version_is_copy_and_comparable() {
    let v: ProfileVersion = PROFILE;
    let w = v;
    assert_eq!(v, w);
}
