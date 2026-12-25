+++
id = "01M9R39XMJCN1Q61PHK31JW9JM"
title = "Slice 3 WP-A: parse_args, render, artifacts (rows 106-114)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T16:20:48Z"
updated = "2026-12-25T06:38:14Z"
idempotency_key = "slice3-wp-a"
labels = ["creates:crates/quartzite/qz/tests/cli_args.rs", "creates:crates/quartzite/qz/tests/report.rs"]
scope = ["crates/quartzite/qz/src/cli.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/cli_args.rs", "crates/quartzite/qz/tests/report.rs", "crates/quartzite/qz/Cargo.toml", "Cargo.lock", "changelog.d/**"]

[[acceptance]]
text = "Given rows 106 to 108, when cargo test -p qz --test cli_args runs, then every row passes"
bound = true

[[acceptance]]
text = "Given rows 109 to 114, when cargo test -p qz --test report runs, then every row passes"
bound = true
+++

WP-A of docs/notes/slice3_plan.md section 8. Red half first (tests against the todo!() stubs), then the green half on this ticket.
