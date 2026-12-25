+++
id = "01MAJCE7ERHWWN22PCFVPHY2QG"
title = "Release 2 stage-2 refusals for the state bracket grammar (Q20311 Q20312 Q20313 Q20320 Q20321 Q20323)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-23T21:20:42Z"
updated = "2026-12-25T06:48:37Z"
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/tests/diag.rs", "conformance/quartzite/Q20311_state_in_angle_brackets/**", "conformance/quartzite/Q20312_state_bracket_list/**", "conformance/quartzite/Q20313_state_bracket_repeated/**", "conformance/quartzite/Q20320_array_index_spelling/**", "conformance/quartzite/Q20321_mode_type_state_bracket/**", "conformance/quartzite/Q20323_borrowed_state_set_undecided/**", "docs/spec/CODES.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/03_stage_2/01_q20001_tier_type_feature_not_in_tier_type_or_uni.md", "crates/lithos/lithos-conformance/tests/state_spelling.rs", ".gitignore"]

[[acceptance]]
text = "tests stateform_* in quartzite-front diag.rs refuse each bracket-grammar shape with its own code, and the conformance cases Q20311 Q20312 Q20313 Q20320 Q20321 Q20323 are registered in CODES.md and the s32 stage-2 table"
bound = true
+++
