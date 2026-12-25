+++
id = "01MAP54N7XJJFBGZ02MJ8Z5E86"
title = "A ramp that moves less than one step of its type in a period is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:30:06Z"
updated = "2026-12-25T08:30:06Z"
idempotency_key = "plan-1-0-V-092"
aliases = ["plan V-092"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-mid/src/body/ramp.rs"]
scope = ["conformance/quartzite/Q26506_rate_step_below_grid/**", "crates/quartzite/quartzite-mid/src/body/ramp.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5298Z4CW16HWNWB0WSAXM"

[[acceptance]]
text = "A rate of 0.001 V/s at a period of 1 ms on V<fixed<i16, 11>>, whose step is 0.49 mV, is Q26506 and prints both numbers; a rate of 0 or less is the same code. The ramp of winder passes."
bound = false
+++

Part of: The controllers of the reference programs are checked where they are written.

Rules: 34.0.

Red test: conformance/quartzite/Q26506_rate_step_below_grid.

Codes: Q26506.

Compare exact values: up times the period of the run line against the grid of the output type. For a context without a period the code does not apply, the call is refused by area D.
