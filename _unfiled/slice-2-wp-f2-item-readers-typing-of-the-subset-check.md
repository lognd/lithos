+++
id = "01M9QJBG3GCKRHRVF3BQYS8995"
title = "Slice 2 WP-F2: item readers, typing of the subset, check_program"
type = "task"
category = "in-progress"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-13T11:24:34Z"
updated = "2026-12-13T11:33:12Z"
labels = ["creates:crates/quartzite/quartzite-front/tests/items.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/check/**", "crates/quartzite/quartzite-front/tests/items.rs", "changelog.d/**"]

[[acceptance]]
text = "Given rows 83 to 85 of docs/notes/slice2_plan.md, when cargo test -p quartzite-front --test items runs, then each row's test passes"
bound = false
+++

WP-F2 of docs/notes/slice2_plan.md section 8, rows 83 to 85.
