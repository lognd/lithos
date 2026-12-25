+++
id = "01M9R39G4Y7G9DPVFZ6XJPRPJP"
title = "Slice 3 WP-FD: front diagnostics carry a position and a filled template (rows 124, 125)"
type = "task"
category = "done"
outcome = "done"
priority = "high"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T16:20:35Z"
updated = "2026-12-25T06:38:09Z"
idempotency_key = "slice3-wp-fd"
labels = ["creates:crates/quartzite/quartzite-front/tests/diag.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/check/**", "crates/quartzite/quartzite-front/src/board/**", "crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/quartzite-front/tests/facts.rs"]

[[acceptance]]
text = "given one input per code the front raises, when stages 0 to 2 run, then the diagnostic renders with render_text, holds no unfilled template placeholder, and its span lies inside the input (row 124)"
bound = true

[[acceptance]]
text = "given a program source with a construct outside the subset, when checked, then the defect is UnsupportedAt with the file, line and column of the construct (row 125, F5)"
bound = true
+++

Package WP-FD of docs/notes/slice3_plan.md section 8. Red half first (tests), green half on the same ticket.
