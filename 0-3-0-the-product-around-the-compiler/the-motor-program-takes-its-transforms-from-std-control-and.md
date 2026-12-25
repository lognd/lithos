+++
id = "01MAP53NMXHH6X8RCN0X5ZY055"
title = "The motor program takes its transforms from std.control, and its own copies are gone"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:34Z"
updated = "2026-12-25T08:29:34Z"
idempotency_key = "plan-1-0-D-116"
aliases = ["plan D-116"]
labels = ["1.0", "area-d"]
scope = ["examples/bldc_esc/firmware/**", "crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52Y5T094BF1K3V3W6GYAJ"

[[acceptance]]
text = "prelude.qz holds constants and shared data only. `clarke_park`, `inv_park` and `svm` come from std.control, the vectors of helpers_vector_01.json pass as before, and the report shows that `current` takes no more time than with the copies."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: lithos 14.5.4.

Red test: qz::examples::the_motor_uses_the_transforms_of_std.

The time matters: area C counted 25 us at the least for `current` as it is compiled today, against a budget of 18 us.
