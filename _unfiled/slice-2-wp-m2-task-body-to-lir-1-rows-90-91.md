+++
id = "01M9QJDB5ZJ2PDW59AVWHW93QE"
title = "Slice 2 WP-M2: task body to LIR@1 (rows 90, 91)"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-13T11:25:35Z"
updated = "2026-12-13T11:25:48Z"
labels = ["creates:crates/quartzite/quartzite-mid/tests/body.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs", "changelog.d/**"]

[[acceptance]]
text = "Given rows 90 and 91 of docs/notes/slice2_plan.md, when cargo test -p quartzite-mid --test body runs, then both tests pass"
bound = false
+++

WP-M2 of docs/notes/slice2_plan.md, rows 90 and 91.
