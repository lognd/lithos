//! Shared fixtures for the regolith-carry tests.
#![allow(dead_code)]

use regolith_carry::{Carry, KindRegistry, PROFILE_V1, ProfileVersion, parse, print};

/// The profiles this test kernel carries.
pub const PROFILES: &[ProfileVersion] = &[PROFILE_V1];

/// 64 zero hex digits.
pub const Z: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// A canonical value carry with placeholder hashes (not yet sealed).
pub fn base_text() -> String {
    format!(
        "lart 1\n\
kind: Register@1\n\
subject: quartzite:esc.t_sample\n\
role: value\n\
origin: derived\n\
posture: model_derived\n\
status: ok\n\
claim_mode: describes\n\
producer: quartzite 0.1.0\n\
profile: regolith-profile 1\n\
numeric_env: exact-rational/dyadic256\n\
platform_scope: any\n\
request_hash: sha256:{Z}\n\
hash: sha256:{Z}\n\
self_hash: sha256:{Z}\n\
computed_from: []\n\
---request\n\
corner: wc\n\
---values\n\
gain: 1/3\n\
t_sample: 0.0000015s\n\
window: {{ hi: 1.2V, lo: 0V }}\n\
---notes\n\
host: \"ci-7\"\n"
    )
}

/// Parse with the builtin registry and the test profiles.
///
/// # Errors
/// The refusal of `parse`.
pub fn p(text: &str) -> Result<Carry, regolith_carry::AcceptError> {
    parse(text.as_bytes(), KindRegistry::builtin(), PROFILES)
}

/// Parse, seal (fill `hash` and `self_hash`) and print.
pub fn sealed(text: &str) -> String {
    let mut c = p(text).expect("fixture parses");
    c.seal();
    String::from_utf8(print(&c)).expect("utf8")
}

/// The code text of a refusal, e.g. `R00804`.
pub fn code_of(text: &str) -> String {
    match p(text) {
        Ok(_) => "accepted".to_owned(),
        Err(e) => e.code().to_string(),
    }
}
