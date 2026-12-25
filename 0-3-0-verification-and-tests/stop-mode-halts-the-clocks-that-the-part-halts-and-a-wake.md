+++
id = "01MAP531N32BHF85B0ZBPJQY2A"
title = "Stop mode halts the clocks that the part halts, and a wake source ends it after its time"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:13Z"
updated = "2026-12-25T08:45:57Z"
idempotency_key = "plan-1-0-V-044"
aliases = ["plan V-044"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/g4/sleep.rs", "creates:crates/quartzite/quartzite-world/tests/g4_sleep.rs"]
scope = ["crates/quartzite/quartzite-world/src/g4/sleep.rs", "crates/quartzite/quartzite-world/tests/g4_sleep.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"

[[links]]
kind = "blocked-by"
target = "01MAP52MY4AS218N2F5MQ76SWH"

[[links]]
kind = "blocked-by"
target = "01MAP52NSP7EM2DJS8EY68Z158"

[[links]]
kind = "blocked-by"
target = "01MAP52WE2ZD1YQ0BRN3HEGHXR"

[[links]]
kind = "blocked-by"
target = "01MAP5WY7FGC5B4WG2EMG7VAZ6"

[[acceptance]]
text = "grow_node sleeps in stop 1 with the core halted and the low-power timer running on. Timer, button and a byte on the RS-485 port each wake it after the time in the part file, on the 16 MHz clock: a program that does not restore its clock prints at a wrong baud rate and its test fails."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 20.6; 21.6.

Red test: quartzite-world::g4_sleep::the_core_wakes_on_the_slow_clock.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A wake source that is already pending ends the sleep at once. The basic timers stand still in stop mode, so the tick loses time: the test of area C for its clock across a sleep runs on this model.
