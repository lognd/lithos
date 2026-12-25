+++
id = "01M9QJG68D6DT0FZPQJ3GMZ890"
title = "Slice 2 WP-M1: context graph, ledger line, unchecked list (rows 86 to 89)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T11:27:08Z"
updated = "2026-12-25T06:37:18Z"
idempotency_key = "slice2-wp-m1"
labels = ["creates:crates/quartzite/quartzite-mid/tests/graph.rs"]
scope = ["crates/quartzite/quartzite-mid/src/graph/**", "changelog.d/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/Cargo.toml"]

[[acceptance]]
text = "Given rows 86, 88 and 89 of docs/notes/slice2_plan.md, when cargo test -p quartzite-mid --test graph runs, then those three tests pass; row 87 is ignored with its IC-QZ gap named"
bound = true
+++

WP-M1 of docs/notes/slice2_plan.md, rows 86 to 89.
