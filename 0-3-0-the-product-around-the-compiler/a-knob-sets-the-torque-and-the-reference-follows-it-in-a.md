+++
id = "01MAP5327SCZYV2NGBHX5J0AB7"
title = "A knob sets the torque, and the reference follows it in a ramp"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:14Z"
updated = "2026-12-25T08:29:14Z"
idempotency_key = "plan-1-0-D-115"
aliases = ["plan D-115"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/esc_starts.rs"]
scope = ["examples/bldc_esc/firmware/**", "crates/quartzite/qz/tests/esc_starts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP5298Z4CW16HWNWB0WSAXM"

[[links]]
kind = "blocked-by"
target = "01MAP52VJBW2QA6P6EN055EZS4"

[[links]]
kind = "blocked-by"
target = "01MAP530RFDD55EW8CDQSNWH75"

[[acceptance]]
text = "The voltage of a potentiometer sets the current reference from 0 A to 10 A. The reference moves at most 50 A/s. A reading under 0.1 V or over 3.2 V counts as a broken wire and gives 0 A. The test drives the pin with a step and reads the reference over time."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: quartzite 12.2, 21.1.

Red test: qz::esc_starts::a_step_of_the_knob_becomes_a_ramp.

Rulings: D-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

`refs` is never written today. A knob needs no parser and no serial port, and somebody at a bench understands it at once. At start the knob has to be at zero before any torque.
