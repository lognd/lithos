+++
id = "01MAP537ADHKRTXH9XE9D88Z88"
title = "Between two readings the node sleeps, and its heater never stays on in its sleep"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:19Z"
updated = "2026-12-25T08:45:59Z"
idempotency_key = "plan-1-0-D-146"
aliases = ["plan D-146"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/grow_parts.rs"]
scope = ["examples/grow_node/**", "crates/quartzite/qz/tests/grow_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52EAHGKHW3TKFC0PZ0V4R"

[[links]]
kind = "blocked-by"
target = "01MAP52NSP7EM2DJS8EY68Z158"

[[links]]
kind = "blocked-by"
target = "01MAP52ZWJTSYWAZBW9CHFVRHH"

[[links]]
kind = "blocked-by"
target = "01MAP53064QYGD28TGG1B146A8"

[[links]]
kind = "blocked-by"
target = "01MAP531N32BHF85B0ZBPJQY2A"

[[links]]
kind = "blocked-by"
target = "01MAP532H2FWN06BFR00NC8QCZ"

[[links]]
kind = "blocked-by"
target = "01MAP5WY7FGC5B4WG2EMG7VAZ6"

[[links]]
kind = "blocked-by"
target = "01MAP5WZF7N94Y8FTP7Z7SVEDT"

[[links]]
kind = "blocked-by"
target = "01MAP5X1P3ZJ7G5ZHSJR9FDP7Y"

[[acceptance]]
text = "With the heater off and both buses quiet for 5 s the node goes into its sleep and wakes by timer, button, or a byte on RS-485, whose first frame may be lost. In sleep the heater pin is low. firmware/not_built is gone."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: quartzite 20.4, 20.6.

Red test: qz::grow_parts::the_heater_pin_is_low_in_every_sleep.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The tests with a broken probe, a hanging bus and a power cut on the whole program are area V and wait for this ticket.
