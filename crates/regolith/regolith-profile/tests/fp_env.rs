//! `fp_env` validation (CANON K19; `T50805 lowering_field_missing`).

use regolith_profile::{FpEnv, FpRounding, Toggle, validate_fp_env};

fn full() -> FpEnv {
    FpEnv {
        contract: Some(Toggle::Off),
        ftz: Some(Toggle::Off),
        rounding: Some(FpRounding::NearestEven),
        libm: Some("picolibc@sha256:0b1c".to_owned()),
    }
}

#[test]
fn complete_record_passes() {
    assert_eq!(validate_fp_env(&full()), Ok(()));
}

#[test]
fn relaxed_values_are_present_not_missing() {
    // Relaxing a value is quartzite Q17203, not this check: presence only.
    let env = FpEnv {
        contract: Some(Toggle::On),
        ftz: Some(Toggle::On),
        ..full()
    };
    assert_eq!(validate_fp_env(&env), Ok(()));
}

#[test]
fn missing_libm_is_t50805() {
    let env = FpEnv {
        libm: None,
        ..full()
    };
    let missing = validate_fp_env(&env).unwrap_err();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].field(), "fp_env.libm");
    assert_eq!(missing[0].code(), "T50805 lowering_field_missing");
    // The conformance case conformance/lithos/T50805_lowering_field_missing/.
    let msg = missing[0].message("esc.release");
    assert_eq!(
        msg,
        "LoweringManifest@1 of esc.release lacks fp_env.libm; add it"
    );
}

#[test]
fn empty_libm_is_missing() {
    let env = FpEnv {
        libm: Some(String::new()),
        ..full()
    };
    let missing = validate_fp_env(&env).unwrap_err();
    assert_eq!(missing[0].field(), "fp_env.libm");
}

#[test]
fn every_missing_field_in_record_order() {
    let missing = validate_fp_env(&FpEnv::default()).unwrap_err();
    let names: Vec<&str> = missing
        .iter()
        .map(regolith_profile::MissingField::field)
        .collect();
    assert_eq!(
        names,
        [
            "fp_env.contract",
            "fp_env.ftz",
            "fp_env.rounding",
            "fp_env.libm"
        ]
    );
}

#[test]
fn missing_field_code_is_never_bare() {
    let missing = validate_fp_env(&FpEnv::default()).unwrap_err();
    for m in &missing {
        assert_eq!(
            regolith_profile::MissingField::code(m),
            "T50805 lowering_field_missing"
        );
    }
}
