+++
id = "01MAP4YYMKNZPBC9B4FGA8XMD5"
title = "One record for each context holds its source, times, waits, sections, signals and owner"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:26:59Z"
updated = "2026-12-25T08:26:59Z"
idempotency_key = "plan-1-0-C-011"
aliases = ["plan C-011"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/src/graph/record.rs"]
scope = ["crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/freeze.rs", "crates/quartzite/quartzite-mid/src/graph/record.rs"]

[[acceptance]]
text = "A test prints the records of blinky, quad_fc and bldc_esc: per context its source, period or least spacing, deadline, budget, level, waits, masked sections, shared objects read and written, contexts it releases, and owner. The three images keep their bytes."
bound = false
+++

Part of: Run lines are read in full and each context has one record.

Rules: 20.0; 20.1; 21.3a.

Red test: quartzite-mid::graph.rs::the_record_of_each_context_is_complete.

The shape in which front, graph, response times and runtime generator meet: freeze it in tests/freeze.rs. Start at `Context` in types.rs (name, kind, level, vector, dispatcher, releases). Lists that later tickets fill are empty.
