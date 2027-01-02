//! The `fp_env` record and its validation (CANON K19; lithos 4.2, decision Q452).

/// `on` / `off` of an `fp_env` switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    /// Enabled.
    On,
    /// Disabled.
    Off,
}

/// The `rounding` member of `fp_env`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FpRounding {
    /// Round to nearest, ties to even.
    NearestEven,
}

/// `fp_env { contract, ftz, rounding, libm: <id@hash> }` as the emitting compiler writes it
/// into its `LoweringManifest@1`; `None` is an absent member.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FpEnv {
    /// Contraction of separate operations into one fused multiply-add.
    pub contract: Option<Toggle>,
    /// Flush to zero.
    pub ftz: Option<Toggle>,
    /// Rounding mode.
    pub rounding: Option<FpRounding>,
    /// The pinned libm, `<id@hash>`.
    pub libm: Option<String>,
}

/// One absent `fp_env` member: `T50805 lowering_field_missing`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingField(&'static str);

impl MissingField {
    /// The field path, such as `fp_env.libm`.
    pub fn field(&self) -> &'static str {
        self.0
    }

    /// The diagnostic code, never bare.
    pub fn code(&self) -> &'static str {
        "T50805 lowering_field_missing"
    }

    /// The registry template (lithos 11.5) for the manifest of `owner` (`esc.release`).
    pub fn message(&self, owner: &str) -> String {
        format!("LoweringManifest@1 of {owner} lacks {}; add it", self.0)
    }
}

/// Check that every `fp_env` member is present (CANON K19). Values are not judged here:
/// relaxing `contract` or `ftz` is quartzite's `Q17203 policy_loosened_without_waiver`.
///
/// # Errors
/// Every absent member, in record order (`contract`, `ftz`, `rounding`, `libm`); an empty
/// `libm` string is absent.
pub fn validate_fp_env(env: &FpEnv) -> Result<(), Vec<MissingField>> {
    let mut missing = Vec::new();
    if env.contract.is_none() {
        missing.push(MissingField("fp_env.contract"));
    }
    if env.ftz.is_none() {
        missing.push(MissingField("fp_env.ftz"));
    }
    if env.rounding.is_none() {
        missing.push(MissingField("fp_env.rounding"));
    }
    if env.libm.as_deref().is_none_or(str::is_empty) {
        missing.push(MissingField("fp_env.libm"));
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}
