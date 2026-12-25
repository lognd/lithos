+++
id = "01MA2H5ES13HSG9X42WCH6XBXB"
title = "quartzite-mid: pct<u16> lowering and run-time single-channel duty (N14-L492 queued part)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T17:35:26Z"
updated = "2026-12-25T06:42:50Z"
scope = ["crates/quartzite/quartzite-mid/**", "conformance/quartzite/**", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/qz/tests/examples.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/quartzite/03_functions_and_profiles/s17_registers_and_register_groups/00_17_registers_and_register_groups.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/03_stage_2/01_q20001_tier_type_feature_not_in_tier_type_or_uni.md"]

[[acceptance]]
text = "FieldBind.dec; every frac-only site of quartzite-mid audited so dec != 0 is never silently accepted; run-time pct<u16> accepted by a single-channel duty with compare (m*counts+5000)/10000 and the port clamp 0..=floor(max*10^4); constant duty outside 0..=100% refused at compile time with a registered code; lower.rs decimal_scale_refused removed; one conformance case per refusal"
bound = true
+++
