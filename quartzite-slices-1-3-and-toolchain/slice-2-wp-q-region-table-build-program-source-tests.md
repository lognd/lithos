+++
id = "01M9QRV5TV2ZBZYH0G2MSXBHS6"
title = "Slice 2 WP-Q: region_table, build_program, source tests, accepted trace, integration review (rows 97, 98, 49, 99, 100)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T13:17:59Z"
updated = "2026-12-25T06:37:34Z"
idempotency_key = "slice2-wp-q"
labels = ["creates:crates/quartzite/qz/tests/source.rs"]
scope = ["crates/**", "conformance/quartzite/**", "changelog.d/**", "docs/notes/**", "docs/spec/**", "docs/spec_review/**", "design/**", "Cargo.lock", "Cargo.toml", "examples/blinky/**"]

[[acceptance]]
text = "Given rows 97, 98, 49, 99 and 100 of docs/notes/slice2_plan.md, when cargo test -p qz --test source runs, then all five pass and e2e/blinky and e2e/baseline build from source to images that run on the emulator"
bound = true

[[acceptance]]
text = "Given the whole workspace, when cargo test --workspace, clippy -D warnings, fmt --check and cargo deny run, then each passes"
bound = true
+++

WP-Q of docs/notes/slice2_plan.md plus the integration loose ends (row 87, lower on GPIO_V2, build.toml of the from-source cases, LATENCY await, output_ops, cargo-shear ignore).
