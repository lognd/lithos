+++
id = "01MA2EEQN9GDGHBYSW5M1VJFXW"
title = "quartzite: pct<uN> type with fail-closed width rules and run-time pct duty (N14-L491 follow-up)"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-17T16:48:05Z"
updated = "2026-12-17T17:35:37Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "changelog.d/**", "docs/spec/quartzite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "pct<uN>/<iN> only where 100% fits; u1..u6,i1..i7, zero/non-integer width, float, bool refused with registered coded diagnostics; widths other than u16 not built by name; mixed width/sign arithmetic refused; off-step constants R25009; constant duty outside 0..=100% refused; run-time pct duty clamped at port; case per refusal, red first"
bound = false

[[acceptance]]
text = "front/type slice of pct<u16> (N14-L492): Q25511/Q25512 coded refusals, widths not built by name, Q25505/R25009/R25001 pairings, written-precision percent literals, mid end refuses decimal-scaled state/let by name, one conformance case per refusal; duty parts moved to ~CH6XBXB"
bound = false
+++
