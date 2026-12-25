+++
id = "01MA5CJZBMG151HW9KCW3W949N"
title = "CA8 cuprite audit V4: v0 row counts as v0 only with a live base case; stub allowlist"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-18T20:13:10Z"
updated = "2026-12-25T06:45:35Z"
labels = ["creates:conformance/cuprite/stub_allowlist.toml"]
scope = ["docs/spec/cuprite/7_21_v0_cut_and_tiers.md", "changelog.d/*", "conformance/cuprite/stub_allowlist.toml"]

[[acceptance]]
text = "7_21 tier-table intro carries the N14-C189 sentence"
bound = true

[[acceptance]]
text = "conformance/cuprite/stub_allowlist.toml lists every v0 cuprite row whose base case is a stub (computed), shrink-only"
bound = true

[[acceptance]]
text = "spec gates and grammar gate pass, new_fail=0"
bound = true
+++
