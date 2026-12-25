+++
id = "01MAP540GY2D458BR79ER3XN7C"
title = "A stepper with its spool, an encoder and two limit switches follow the step pulses"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:45Z"
updated = "2026-12-25T08:29:45Z"
idempotency_key = "plan-1-0-V-063"
aliases = ["plan V-063"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/stepper.rs", "creates:crates/quartzite/quartzite-world/tests/stepper.rs"]
scope = ["crates/quartzite/quartzite-world/src/stepper.rs", "crates/quartzite/quartzite-world/tests/stepper.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZJ81GRYKHS5N6P9X64CE"

[[links]]
kind = "blocked-by"
target = "01MAP53XQXSTYBC2570D6Q4Q50"

[[links]]
kind = "blocked-by"
target = "01MAP53Y14MP75VN4REDAP0HYA"

[[acceptance]]
text = "The model turns one step for each pulse below the pull-out speed of its motor row and loses steps above it. A ramp that is too steep loses steps and the encoder shows it; a limit switch that opens ends the motion within the time that the program states."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 28.

Red test: quartzite-world::stepper::a_ramp_too_steep_loses_steps.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Model: the rotor follows as long as the torque for the acceleration of spool and rotor is below the pull-out torque at that speed. Which steps are lost need not be exact, that some are lost has to be.
