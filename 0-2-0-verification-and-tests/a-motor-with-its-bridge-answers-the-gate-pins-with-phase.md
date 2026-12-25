+++
id = "01MAP50W811H7X4V8J2WGZ4BZ7"
title = "A motor with its bridge answers the gate pins with phase currents and a speed"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:02Z"
updated = "2026-12-25T08:28:02Z"
idempotency_key = "plan-1-0-V-024"
aliases = ["plan V-024"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/motor.rs", "creates:crates/quartzite/quartzite-world/tests/motor.rs", "creates:tools/motor_reference.py"]
scope = ["crates/quartzite/quartzite-world/src/motor.rs", "crates/quartzite/quartzite-world/tests/motor.rs", "tools/motor_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP50SVBJW7QWRKS5GZT39DW"

[[links]]
kind = "blocked-by"
target = "01MAP50V3NTRPA7NQY1Y85ZHVG"

[[acceptance]]
text = "With a locked rotor the current follows the closed form of R and L within 0.5 percent. Over 20 ms with a free rotor currents and speed agree within 1 percent with a second program in tools/ that is written from the equations and not from this code."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 28; lithos 14.5.4.

Red test: quartzite-world::motor::a_locked_rotor_follows_the_closed_form.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Integrate from switching edge to switching edge. The sin and cos of the host differ between platforms and break equal results: turn a unit vector by small steps. esc_a.cup takes its rotor from hematite; the board must state the inertia itself.
