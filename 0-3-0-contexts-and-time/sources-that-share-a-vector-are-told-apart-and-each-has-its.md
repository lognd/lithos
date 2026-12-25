+++
id = "01MAP53FD6Y8X82XKHF6KA5388"
title = "Sources that share a vector are told apart, and each has its own budget and row"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:27Z"
updated = "2026-12-25T08:46:00Z"
idempotency_key = "plan-1-0-C-024"
aliases = ["plan C-024"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[links]]
kind = "blocked-by"
target = "01MAP5WVR5RM79WK4SHWM20FGK"

[[acceptance]]
text = "Arrows from `tim1.update` and `tim16.update`, which share a vector on the G474, give one entry that reads each enabled flag once and runs each set handler once, in the order of the file. Each source has its own budget, spacing and line in the context list."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 20.2.

Red test: quartzite-mid::runtime.rs::a_shared_vector_serves_each_set_source_once.

20.2 line 8 is the rule. The level of the vector comes from the shortest deadline of its sources. A driver may own one source and the program another one on the same vector.
