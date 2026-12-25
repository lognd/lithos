+++
id = "01MAP4ZNC9QP865W9FBA735JFN"
title = "Every check of qz with a subject leaves a row, and a check that did not run an open one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:22Z"
updated = "2026-12-25T08:27:22Z"
idempotency_key = "plan-1-0-V-068"
aliases = ["plan V-068"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/rows.rs"]
scope = ["crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/rows.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZMH31YZN1EEZFKSZF66N"

[[acceptance]]
text = "For hello_blink the list has one row for each deadline, pin, clock, lock and size that was judged, with its place and the numbers it read. The 32 checks that `qz build` calls not run are open rows with the reason `not built`, and the line that counts them is gone."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.4.

Red test: qz::rows::every_unrun_check_is_an_open_row.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

UNCHECKED_SLICE_2 in quartzite-mid/src/types.rs and CLI_UNCHECKED in qz/src/report.rs hold the names of today. One check may leave many rows, one for each subject.
