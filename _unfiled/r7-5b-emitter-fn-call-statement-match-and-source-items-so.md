+++
id = "01MB6D3ABAE2D0GA4XSDCZ1CE6"
title = "R7-5b emitter: fn, call statement, match and source items so the 6 Q34123 cases (and 14 Q20324, 4 Q25818, Q25815) are refused at the word or arm"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 8
reporter = "logandapp"
created = "2026-12-31T15:57:02Z"
updated = "2027-01-01T02:27:10Z"
idempotency_key = "r7-5b-emitter-items"
labels = ["standalone"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/qz/**", "crates/quartzite/quartzite-mid/**", "conformance/quartzite/**", "changelog.d/**"]

[[acceptance]]
text = "the 5 Q34123 cases with a call (all but the interrupt case) are refused at the word or at the arm, refuse side only"
bound = true

[[acceptance]]
text = "catch return, an arm that returns, and the arm none => {} give no finding"
bound = true
+++

Standalone: emitter work split from R7-5
