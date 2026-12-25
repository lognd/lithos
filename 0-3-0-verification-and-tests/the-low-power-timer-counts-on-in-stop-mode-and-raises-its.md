+++
id = "01MAP52WE2ZD1YQ0BRN3HEGHXR"
title = "The low-power timer counts on in stop mode and raises its line at the right count"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:08Z"
updated = "2026-12-25T08:45:55Z"
idempotency_key = "plan-1-0-V-043"
aliases = ["plan V-043"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/lptim.rs", "creates:crates/quartzite/quartzite-world/tests/lptim.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/lptim.rs", "crates/quartzite/quartzite-world/tests/lptim.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"

[[links]]
kind = "blocked-by"
target = "01MAP5WXXPRHFRE3F8BGGP0138"

[[links]]
kind = "blocked-by"
target = "01MAP5X1P3ZJ7G5ZHSJR9FDP7Y"

[[acceptance]]
text = "LPTIM1 on the slow inner oscillator with a reload of 31 raises its line every 32 clocks, at a frequency that the harness chooses in 29.5 to 34 kHz; it counts on while the core clock stands; a reload that is written before the last one has arrived is lost, as on the part, and its flag says when it has arrived."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.1; 20.6.

Red test: quartzite-world::rtc::an_alarm_fires_across_the_end_of_a_month.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The counter runs on a clock of its own: two reads in a row may differ, the driver reads until two agree, and the model has to show a torn read once in a while. The calendar block is not in 1.0 (H-Q9).
