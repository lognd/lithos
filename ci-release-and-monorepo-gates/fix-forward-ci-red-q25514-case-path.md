+++
id = "01MA32MCBSNS0VRVNJSHP6CHB6"
title = "Fix-forward CI red: Q25514 case path"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
class = "expedite"
points = 1
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-17T22:40:41Z"
updated = "2026-12-25T06:43:08Z"
scope = ["docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/quartzite/Q25514_pct_range_invalid*/**", "crates/quartzite/qz/tests/pwm_cases.rs", "crates/quartzite/quartzite-front/**"]

[[acceptance]]
text = "given the case dir renamed to Q25514_pct_range_invalid, when codes_lint and nextest -p lithos-conformance -p regolith-diag -p qz run, then all pass"
bound = true
+++
