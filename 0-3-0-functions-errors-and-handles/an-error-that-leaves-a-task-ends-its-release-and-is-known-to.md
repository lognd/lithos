+++
id = "01MAP53AVSHHDY7J5E8GZ28NKY"
title = "An error that leaves a task ends its release and is known to its run line"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:23Z"
updated = "2026-12-25T08:29:23Z"
idempotency_key = "plan-1-0-E-048"
aliases = ["plan E-048"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/qz/src/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP532T3TFTZY8C2ZWQNX441"

[[acceptance]]
text = "`let v = try batt.read();` in a task runs the cleanups, ends the release and leaves the number of the error in one word of the task; the report lists for each task the errors, and `none`, that can leave it."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 15.5; 20.1; 23.3.

Red test: quartzite-mid::body::an_error_that_leaves_a_task_ends_its_release.

A task body has an inferred set and an inferred none (15.5): the union of ~WQNX441 (E-035). The reaction `on .error` with its limit (Q34706, Q34708) is area C and reads this word and this list. `orelse return;` is no error and a line of E-049.
