+++
id = "01MAP515FVP8595677K0XSQJTA"
title = "Test files are read from the tree"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:12Z"
updated = "2026-12-25T08:28:12Z"
idempotency_key = "plan-1-0-F-045"
aliases = ["plan F-045"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/testnames.rs", "crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/quartzite-front/tests/testplan.rs", "crates/quartzite/quartzite-front/tests/testnames.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YX0K198THXH682Q9S8PB"

[[acceptance]]
text = "testnames.rs and testplan.rs take `test`, `probe`, `world`, `drive` and `expect` from the tree; `expect e: count(p) in 1..=3 aftr 20ms;` is answered with `after`; the test plans of all examples are unchanged."
bound = false
+++

Part of: The checks of quartzite read the tree and never the text.

Rules: lithos 11.2; quartzite 28.

Red test: quartzite-front::testplan::a_misspelt_after_is_answered_with_after.

Two readers of one file: testnames.rs resolves names, testplan.rs makes the plan.
