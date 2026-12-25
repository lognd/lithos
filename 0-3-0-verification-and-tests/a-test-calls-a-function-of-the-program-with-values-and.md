+++
id = "01MAP5259DM6KM5Q45DNTQ36F6"
title = "A test calls a function of the program with values and compares what it returns"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:28:44Z"
updated = "2026-12-25T08:28:44Z"
idempotency_key = "plan-1-0-V-050"
aliases = ["plan V-050"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/flight_tests.rs"]
scope = ["crates/quartzite/qz/src/runner.rs", "crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/qz/tests/flight_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDFSX22NJS1ZPHCW3XWM"

[[links]]
kind = "blocked-by"
target = "01MAP523Z1C8F607ZE79D7YVR9"

[[acceptance]]
text = '`expect level: mix4(0V, 0V) == 50%` passes in quad_fc, and `mix4 matches table("mix4.csv")` runs 1000 rows of inputs and results in under 1 s. A function with a pin, a sensor or a shared object in its parameters is refused at the call with the reason.'
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.3; 15.

Red test: qz::flight_tests::a_function_is_called_with_values.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Run the machine code: Emu::run_entry starts at an address today but passes no arguments. A function that the program never calls is not in the image; build it into a test image and say so in the result.
