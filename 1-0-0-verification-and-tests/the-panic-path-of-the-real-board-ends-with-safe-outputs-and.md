+++
id = "01MAP55APX1NYQM2JMM6BK95S7"
title = "The panic path of the real board ends with safe outputs and the right stored reason"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:28Z"
updated = "2026-12-25T08:30:28Z"
idempotency_key = "plan-1-0-V-109"
aliases = ["plan V-109"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/bench.rs", "creates:crates/quartzite/qz/tests/bench.rs"]
scope = ["crates/quartzite/qz/src/bench.rs", "crates/quartzite/qz/tests/bench.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZW7EVWABJGAPQY4JZ0DM"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[acceptance]]
text = "A step asks for a panic through the probe. Every output with a `safe` line reads its off level within the time that the board states, and after the restart the stored record has the reason that was asked for; an output that stays on fails with its name."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4; 23.3.

Red test: qz::bench::the_panic_step_checks_outputs_and_reason.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Read the input registers of the pins, not the output registers: only they show what the net does. The motor stage is without supply in this step.
