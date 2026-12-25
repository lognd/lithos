+++
id = "01MAP4ZQ0J0Z0VTVN58EHNVH8Q"
title = "No image takes a timer to watch budgets"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:24Z"
updated = "2026-12-25T08:27:24Z"
idempotency_key = "plan-1-0-C-101"
aliases = ["plan C-101"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-mid/tests/freeze.rs", "examples/**", "conformance/quartzite/**", "conformance/lithos/**"]

[[acceptance]]
text = "The ten examples and the 63 files of cases that write `budget_timer:` pass without it. Their images have no expiry vector, no arming at a dispatch and one timer less in the resource list. The line `budget_timer: board.tim7` in a program is refused as not needed."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 20.4.

Red test: quartzite-mid::graph.rs::blinky_has_no_expiry_context.

Rulings: C-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Remove `expiry` and the arm and disarm of `dispatch` (rt/units.rs), and `rt.expiry` in graph/mod.rs. Trap: `rt.expiry` holds priority value 0 today, and a threshold of 0 masks nothing (`raise_for`), so keep value 0 free.
