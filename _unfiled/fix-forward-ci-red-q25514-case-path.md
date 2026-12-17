+++
id = "01MA32MCBSNS0VRVNJSHP6CHB6"
title = "Fix-forward CI red: Q25514 case path"
type = "bug"
category = "done"
outcome = "done"
priority = "critical"
class = "expedite"
points = 1
reporter = "logandapp"
created = "2026-12-17T22:40:41Z"
updated = "2026-12-17T22:57:57Z"
scope = ["docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/quartzite/Q25514_pct_range_invalid*/**", "crates/quartzite/qz/tests/pwm_cases.rs", "crates/quartzite/quartzite-front/**"]

[[acceptance]]
text = "given the case dir renamed to Q25514_pct_range_invalid, when codes_lint and nextest -p lithos-conformance -p regolith-diag -p qz run, then all pass"
bound = true
+++
