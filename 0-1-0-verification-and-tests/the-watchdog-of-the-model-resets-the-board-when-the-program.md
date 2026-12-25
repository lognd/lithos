+++
id = "01MAP4ZBTYQBPFTVHXGXY0VVC8"
title = "The watchdog of the model resets the board when the program stops refreshing it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:13Z"
updated = "2026-12-25T08:27:13Z"
idempotency_key = "plan-1-0-V-015"
aliases = ["plan V-015"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/iwdg.rs", "creates:crates/quartzite/quartzite-world/tests/iwdg.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/iwdg.rs", "crates/quartzite/quartzite-world/tests/iwdg.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z8V4EM6R31E0W886QMG2"

[[links]]
kind = "blocked-by"
target = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"

[[acceptance]]
text = "An image that loops in its only task is reset within the reload time at the slowest LSI of the part file. The next start reads the reset cause `iwdg`, and the result of the test names the reset with its time; a write without the key changes nothing."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 21.4; 16.2.

Red test: quartzite-world::iwdg::a_stuck_task_ends_in_a_watchdog_reset.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A reset keeps RAM and the cause bits of RCC_CSR and clears the rest: the stored panic record depends on it. PVU and RVU stay set for some LSI cycles, and the startup waits for them.
