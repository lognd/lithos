+++
id = "01M9QGA6ZRXJC152NQ8TSTX5R2"
title = "Slice 2 WP-C: N14-L411 in code (LI8 idle end, LI9 entry runs, StartupSpec.early, emu entry run and wfi count, corpus forms)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T10:48:55Z"
updated = "2026-12-25T06:36:44Z"
labels = ["creates:conformance/quartzite/_toolchain/e2e/then_counter/**"]
scope = ["crates/quartzite/quartzite-lir/**", "crates/quartzite/quartzite-rt/**", "crates/quartzite/quartzite-emu/**", "crates/quartzite/quartzite-corpus/**", "crates/quartzite/quartzite-native/tests/conform.rs", "crates/quartzite/qz/tests/build.rs", "conformance/quartzite/_toolchain/interp/**", "conformance/quartzite/_toolchain/README.md", "changelog.d/**", "conformance/quartzite/_toolchain/e2e/then_counter/**"]

[[acceptance]]
text = "Given rows 72 to 77 of docs/notes/slice2_plan.md, when cargo test runs on quartzite-lir, -rt, -corpus, -native, then each row's test passes"
bound = true

[[acceptance]]
text = "Given the interp and e2e/then_counter corpus of WP-C, when the corpus tests run, then every case's trace equals trace.txt"
bound = true
+++

WP-C of docs/notes/slice2_plan.md, rows 72 to 77.
