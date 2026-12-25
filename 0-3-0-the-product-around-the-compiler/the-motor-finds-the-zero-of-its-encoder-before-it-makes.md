+++
id = "01MAP52VJBW2QA6P6EN055EZS4"
title = "The motor finds the zero of its encoder before it makes torque"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:07Z"
updated = "2026-12-25T08:29:07Z"
idempotency_key = "plan-1-0-D-114"
aliases = ["plan D-114"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/esc_starts.rs"]
scope = ["examples/bldc_esc/firmware/**", "crates/quartzite/qz/tests/esc_starts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52P2Z4Z5F337VERKC2ZN6"

[[acceptance]]
text = "After switching on, the program holds a current on the d axis for 300 ms, then takes the encoder count there as zero. On the simulated motor with the rotor at eight start angles a positive reference then turns it forward each time. Without the step it turns the wrong way or not at all at some of them."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: quartzite 12.1.

Red test: qz::esc_starts::a_positive_reference_turns_forward_from_any_angle.

Rulings: D-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

The timer counts from 0 at every reset, wherever the rotor stands. Seven pole pairs: an error of 13 degrees of the shaft is a quarter of an electrical turn. Friction can hold the rotor beside the zero: ramp the current up.
