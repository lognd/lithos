+++
id = "01M9QGDZQAAR8QZQ1BHGGF6B5S"
title = "Slice 2 WP-B: back-end coverage A5 owed (ops_pool, ops_branch, ops_frame; row 78)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T10:50:59Z"
updated = "2026-12-25T06:36:47Z"
idempotency_key = "slice2-wp-b"
labels = ["creates:conformance/quartzite/_toolchain/e2e/ops_*/**"]
scope = ["crates/quartzite/quartzite-native/src/**", "crates/quartzite/quartzite-mc/src/**", "crates/quartzite/quartzite-link/src/**", "crates/quartzite/quartzite-emit/src/**", "crates/quartzite/quartzite-obj/src/**", "crates/quartzite/quartzite-emit/tests/**", "conformance/quartzite/_toolchain/e2e/ops_*/**", "conformance/quartzite/_toolchain/mc/**"]

[[acceptance]]
text = "Given e2e/ops_pool, ops_branch and ops_frame, when the e2e tests of rows 20, 29, 32 and 34 run, then each new case passes"
bound = true

[[acceptance]]
text = "Given e2e/ops_pool, when stage9.rs::a_pool_load_outside_its_pool_is_an3 runs, then a pool load moved to another function is AN3 pool_load_outside_pool"
bound = true
+++

WP-B of docs/notes/slice2_plan.md section 8.
