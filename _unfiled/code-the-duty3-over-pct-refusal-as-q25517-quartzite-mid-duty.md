+++
id = "01MA522AEA1A8M33WN8K3NB68H"
title = "code the Duty3-over-pct refusal as Q25517 (quartzite-mid duty.rs)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T17:09:17Z"
updated = "2026-12-25T06:45:00Z"
scope = ["crates/quartzite/quartzite-mid/src/body/duty.rs", "crates/quartzite/quartzite-mid/tests/duty3.rs", "conformance/quartzite/Q25517_pct_form_not_built__duty3*/**", "crates/quartzite/qz/tests/pwm_cases.rs"]

[[acceptance]]
text = "a Duty3 with a pct field is refused as MidFailure::User with Q25517 pct_form_not_built, both conversions printed verbatim in the fix-it; the uncoded Err(String) path no longer escapes; binary Duty3 behaviour is unchanged."
bound = true
+++
