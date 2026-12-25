+++
id = "01MAP50YM62WYF0926RN4FBKSY"
title = "A trip of the break input or a panic takes every gate to its off level"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:05Z"
updated = "2026-12-25T08:28:05Z"
idempotency_key = "plan-1-0-V-022"
aliases = ["plan V-022"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/timer.rs", "creates:crates/quartzite/quartzite-world/tests/tim_advanced.rs"]
scope = ["examples/bldc_esc/firmware/tests/**", "crates/quartzite/quartzite-world/src/st/timer.rs", "crates/quartzite/quartzite-world/tests/tim_advanced.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZN3101X68603SZR4V86B"

[[links]]
kind = "blocked-by"
target = "01MAP50V3NTRPA7NQY1Y85ZHVG"

[[acceptance]]
text = "With the fault line of the gate driver pulled low at 2 ms all eight gates of bldc_esc are off within the time of the manual and stay off until the program enables them. A panic in `current` has the same end within 8 ms, the bound of the board row `hard_fault`."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 23.5; 5.1a.

Red test: quartzite-world::tim_advanced::a_trip_takes_every_gate_to_its_off_level.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

OSSI, OSSR and the lock level decide what a pin does while MOE is 0, and the pull-downs of the board do the rest. A `fault <net>: stuck_low at ..` is enough here, the driver chip needs no model.
