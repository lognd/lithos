+++
id = "01MAP5462RNTR8R1ZFMP5T297H"
title = "On AVR the end of a handler runs the ready tasks with interrupts enabled"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:50Z"
updated = "2026-12-25T08:29:50Z"
idempotency_key = "plan-1-0-C-142"
aliases = ["plan C-142"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/tail.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-rt/**", "crates/quartzite/quartzite-mid/tests/tail.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP542GS18J9DYVA9DZAJTW8"

[[links]]
kind = "blocked-by"
target = "01MAP5440RK49S29SNW3BVBR4M"

[[acceptance]]
text = "With `task_level: tail` a handler that released a task runs it after its own work, interrupts on, and an interrupt of a task runs only what is above it. No task starts inside a region that keeps a ceiling at or above it, and none runs on top of itself."
bound = false
+++

Part of: The runtime runs on AVR with one level of handlers.

Rules: 20.0; 20.4.

Red test: quartzite-mid::tail.rs::a_level_never_runs_on_top_of_itself.

Rulings: C-Q12 (docs/spec/quartzite/1.0/RULINGS.md).

graph/mod.rs refuses `task_level: tail` today. The end of a section that keeps a ceiling runs the tail too, else a released task waits for the next interrupt. The first text started tasks inside such a section: 5,314 of 7,936 programs failed.
