+++
id = "01M9P8W75SFSZV93G00C1C7QPC"
title = "regolith-uncertain: Band affine engine, compare, stat, narrows_ok (T03, IC-BAND)"
type = "task"
category = "in-progress"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-12T23:19:42Z"
updated = "2026-12-12T23:19:57Z"
idempotency_key = "t03-regolith-uncertain"
scope = ["crates/regolith/regolith-uncertain/**"]

[[acceptance]]
text = "cargo test -p regolith-uncertain passes, including containment property tests and the compare and affine vectors"
bound = false
+++
