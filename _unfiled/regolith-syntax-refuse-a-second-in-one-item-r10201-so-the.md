+++
id = "01MA4PMEECF23CTN717X32ZT74"
title = "regolith-syntax: refuse a second = in one item (R10201) so the second_equals corpus tag holds"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
reporter = "logandapp"
created = "2026-12-18T13:49:29Z"
updated = "2026-12-18T14:26:28Z"
scope = ["crates/regolith/regolith-syntax/src/check.rs", "changelog.d/**"]

[[acceptance]]
text = "regolith-syntax corpus test passes and CI nextest has no failures"
bound = true
+++
