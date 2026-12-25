+++
id = "01M9R6TQ9MEDQ2S884HDAKZGAD"
title = "Slice 3 WP-Q3: check_program_graph, run, main; qz check and qz build end to end on examples/blinky (rows 45, 128-136, 138, 139)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-13T17:22:25Z"
updated = "2026-12-25T06:38:24Z"
idempotency_key = "slice3-wp-q3"
labels = ["creates:crates/quartzite/qz/tests/cli.rs", "creates:crates/quartzite/qz/tests/exit_classes.rs"]
scope = ["crates/quartzite/qz/src/main.rs", "crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/Cargo.toml", "Cargo.lock", "changelog.d/**", "crates/quartzite/qz/tests/cli.rs", "crates/quartzite/qz/tests/exit_classes.rs"]

[[acceptance]]
text = "Given rows 45, 128 to 136, 138 and 139, when cargo test -p qz --test cli --test exit_classes runs, then every row passes"
bound = true

[[acceptance]]
text = "Given the rest of the qz tests, when cargo test -p qz runs, then every test passes"
bound = true
+++

WP-Q3 of docs/notes/slice3_plan.md section 8. Red half first (binary tests against the todo!() stubs, committed), then the green half, then the integration review. Cargo.toml is in scope for the qz -> quartzite-native edge the binary needs for its backend (intra-group, 14.2).
