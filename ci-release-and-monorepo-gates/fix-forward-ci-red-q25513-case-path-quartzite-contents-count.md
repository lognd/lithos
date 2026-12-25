+++
id = "01MA2VTMM5RG71H5Z4E815PB5Q"
title = "Fix-forward CI red: Q25513 case path, quartzite contents count, index"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
class = "expedite"
points = 1
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-17T20:41:46Z"
updated = "2026-12-25T06:43:03Z"
scope = ["docs/spec/CODES.md", "docs/spec/registry/**", "conformance/quartzite/Q25513_duty_out_of_range*/**", "crates/quartzite/qz/tests/pwm_cases.rs", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "given the registry fix, when codes_lint, codes_index check and nextest -p regolith-diag -p lithos-conformance run, then all pass"
bound = true
+++
