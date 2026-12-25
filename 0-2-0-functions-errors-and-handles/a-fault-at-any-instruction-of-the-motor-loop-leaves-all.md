+++
id = "01MAP51KG18Q0YDVJG0T4EE8AK"
title = "A fault at any instruction of the motor loop leaves all eight gates off"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:28:26Z"
updated = "2026-12-25T08:28:26Z"
idempotency_key = "plan-1-0-E-134"
aliases = ["plan E-134"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5YDW0F63BNQ6N24FVVC"

[[links]]
kind = "blocked-by"
target = "01MAP5037M6XATQBWRXF2EDEEZ"

[[links]]
kind = "blocked-by"
target = "01MAP50YM62WYF0926RN4FBKSY"

[[links]]
kind = "blocked-by"
target = "01MAP5189WESFH2WQH7N1P73EB"

[[acceptance]]
text = "For each instruction of `current` and `regen` a run of the emulator with a HardFault there ends with the outputs of tim1 disabled and a reset request, inside the time of E-132."
bound = false
+++

Part of: The bridge of the motor is off in a proved time after any fault.

Rules: 23.5.

Red test: qz::examples::a_fault_at_any_instruction_of_the_motor_loop_opens_the_bridge.

A few thousand short runs; keep the test under ten seconds. A stray interrupt and a late task take the same path and get one run each.
