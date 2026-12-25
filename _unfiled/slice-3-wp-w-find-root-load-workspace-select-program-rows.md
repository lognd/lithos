+++
id = "01M9R39Y13853MXH63VMFY2HXT"
title = "Slice 3 WP-W: find_root, load_workspace, select_program (rows 115-123, 137)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T16:20:49Z"
updated = "2026-12-25T06:38:16Z"
idempotency_key = "slice3-wp-w"
labels = ["creates:crates/quartzite/qz/tests/workspace.rs"]
scope = ["crates/quartzite/qz/src/workspace.rs", "crates/quartzite/qz/src/select.rs", "crates/quartzite/qz/tests/workspace.rs", "changelog.d/**"]

[[acceptance]]
text = "Given rows 115 to 123 and 137, when cargo test -p qz --test workspace runs, then every row passes"
bound = true
+++

WP-W of docs/notes/slice3_plan.md section 8. Red half first (tests against the todo!() stubs), then the green half on this ticket, after WP-X and WP-MAG.
