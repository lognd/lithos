+++
id = "01M9QE3413ADMDC4B3DHPVA0FK"
title = "Slice 2 WP0+WP-S: decide holes O1-O8, freeze IC-QZ as compiling stubs, canonical blinky.qz"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T10:10:05Z"
updated = "2026-12-25T06:36:39Z"
scope = ["docs/spec/**", "docs/spec_review/**", "docs/notes/**", "examples/blinky/**", "crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/regolith/regolith-tir/**", "crates/quartzite/qz/**", "Cargo.toml", "Cargo.lock", "design/**", "tools/**"]

[[acceptance]]
text = "Given holes O1 to O8 of docs/notes/slice2_plan.md, when docs/spec/DECISIONS.md is read, then each has a numbered decision row applied in its section"
bound = true

[[acceptance]]
text = "Given section 5 of the plan, when cargo check runs on the workspace, then quartzite-front, quartzite-mid and qz compile with the IC-QZ signatures"
bound = true

[[acceptance]]
text = "Given examples/blinky/blinky/blinky.qz, when it is read, then it holds no retired spelling of quartzite 2.6"
bound = true
+++

WP0 and WP-S of docs/notes/slice2_plan.md, plus finding F3.
