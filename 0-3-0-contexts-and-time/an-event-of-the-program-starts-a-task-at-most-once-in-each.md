+++
id = "01MAP52BNGHZ1RBGK6TYM4KJBH"
title = "An event of the program starts a task, at most once in each stated spacing"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:51Z"
updated = "2026-12-25T08:28:51Z"
idempotency_key = "plan-1-0-C-026"
aliases = ["plan C-026"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/body/**", "conformance/quartzite/Q34210_*/**", "conformance/quartzite/Q34805_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[acceptance]]
text = "`e -> run t(..) every >= 10ms deadline 5ms budget 50us;` runs `t` once for each signal and holds a second signal back until 10 ms have passed. A line without a spacing that anything bounds is Q34805; a ring of tasks that start each other is Q34210."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 20.1; 21.3a.

Red test: quartzite-mid::graph.rs::an_event_started_task_takes_the_period_of_its_signaller.

Codes: Q34210 Q34805.

The item `event` is new too (items/mod.rs). The dispatcher of the started task keeps the spacing, not the signaller. The reference program of 21.3a returns Q34210 for a ring; use the same graph.
