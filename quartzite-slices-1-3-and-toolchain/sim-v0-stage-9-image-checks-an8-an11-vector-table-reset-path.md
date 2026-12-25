+++
id = "01MA3R28AHHXH3YVNBENAMV4ZC"
title = "sim V0: stage-9 image checks AN8-AN11 (vector table, reset path, segments, RAM extents)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-18T04:55:16Z"
updated = "2026-12-25T06:43:44Z"
labels = ["creates:crates/quartzite/quartzite-emit/tests/stage9_layout.rs", "creates:crates/quartzite/qz/tests/image_selfcheck.rs"]
scope = ["crates/quartzite/quartzite-emit/src/**", "crates/quartzite/qz/src/**", "crates/quartzite/quartzite-emit/tests/stage9_layout.rs", "crates/quartzite/qz/tests/image_selfcheck.rs", "crates/quartzite/qz/tests/report.rs"]

[[acceptance]]
text = "qz image self-check (image_selfcheck tests) and quartzite-emit stage-9 image checks (stage9 tests) pass"
bound = true
+++
