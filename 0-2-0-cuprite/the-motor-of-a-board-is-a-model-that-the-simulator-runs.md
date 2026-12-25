+++
id = "01MAP50SVBJW7QWRKS5GZT39DW"
title = "The motor of a board is a model that the simulator runs, built from the facts of its parts"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:00Z"
updated = "2026-12-25T08:28:00Z"
idempotency_key = "plan-1-0-U-100"
aliases = ["plan U-100"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/plant.rs"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "conformance/cuprite/C53903_plant_valid_missing/**", "examples/bldc_esc/board/esc_a.cup", "examples/bldc_esc/pkgs/lib.example/facets.cupp", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/plant.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "The netlist carries for `plant drive_a` the phase resistance, inductance, voltage constant, pole pairs, bus capacitance, rotor inertia and friction as ranges, and the box they hold in; a plant without `valid` is C53903; the simulator reads it and firmware/tests/current_step.qz runs on it."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.13 Plant composer; 7.19.

Red test: conformance/cuprite/C53903_plant_valid_missing.

Codes: C53903.

Rulings: U-Q19 (docs/spec/quartzite/1.0/RULINGS.md).

The text composes the rotor from hematite, which is not in 1.0: `rotor: { j: .., b: .. }` in the part file of the motor. board.rs skips the whole `plant` block today.
