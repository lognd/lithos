+++
id = "01MAP54JP0143PS4KRE42MY2M6"
title = "More levels than the core has are joined from the longest deadline up, and the report says so"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:30:03Z"
updated = "2026-12-25T08:30:03Z"
idempotency_key = "plan-1-0-C-133"
aliases = ["plan C-133"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5478Y5067VC6BKF9YT99M"

[[acceptance]]
text = "On a core with four levels, one of them for the tick, tasks with five deadlines get three levels: the three longest share one, the report names them and the table counts them as one level. A handler level and a task level are never joined."
bound = false
+++

Part of: The runtime runs on the Cortex-M0+ of an RP2040.

Rules: 20.1; 20.4.

Red test: quartzite-mid::graph.rs::five_deadlines_on_three_task_levels_are_joined_and_printed.

The tick stays above every task level: a limit of a wait must end while tasks run. If handlers alone need more levels than there are, join handlers with handlers. The rule must give the same result for the same program.
