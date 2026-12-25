+++
id = "01MAP512Y046TN5H5E9NTHZZ3P"
title = "The motor program meets every deadline with the computed times of its bodies and its runtime"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP512G9GY0775CGH6XEKDVG"
reporter = "logandapp"
created = "2026-12-25T08:28:09Z"
updated = "2026-12-25T08:28:09Z"
idempotency_key = "plan-1-0-C-082"
aliases = ["plan C-082"]
labels = ["1.0", "area-c"]
scope = ["examples/bldc_esc/**", "crates/quartzite/qz/tests/examples.rs", "crates/quartzite/quartzite-mid/src/rt/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZF5C9Q81QJ3QYHTV3542"

[[links]]
kind = "blocked-by"
target = "01MAP4ZGJ88TXCGXE8XPNG23C0"

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQ0J0Z0VTVN58EHNVH8Q"

[[links]]
kind = "blocked-by"
target = "01MAP4ZR47PSMAFA7R1TMC2BS8"

[[links]]
kind = "blocked-by"
target = "01MAP50Z6B3NZQBPSJJ0EGNPV7"

[[acceptance]]
text = "The table of bldc_esc has a met row for `current` (T 50 us, D 40 us) and `regen` (T = D = 20 us) with the tick at 50 kHz, dispatch and exception entry counted, and prints what is left of each deadline."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: 21.3a.

Red test: qz::examples.rs::the_motor_prints_a_met_row_for_each_context.

Today `current` takes 25 to 40 us and the tick with the dispatch of `regen` 3 to 5 us of every 20 us, so the row is missed. After the back end, make the tick cheaper: one compare for each task, no loop over the watched tasks in each tick.
