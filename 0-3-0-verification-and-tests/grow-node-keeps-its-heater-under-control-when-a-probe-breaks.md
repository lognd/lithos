+++
id = "01MAP53ET12VZWZEV1VW1YB8VF"
title = "grow_node keeps its heater under control when a probe breaks, a bus hangs or power fails"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:27Z"
updated = "2026-12-25T08:29:27Z"
idempotency_key = "plan-1-0-V-053"
aliases = ["plan V-053"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/flight_tests.rs"]
scope = ["examples/grow_node/firmware/tests/**", "crates/quartzite/qz/tests/flight_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52WQ66K7MJZABFJ8HZH2B"

[[links]]
kind = "blocked-by"
target = "01MAP531N32BHF85B0ZBPJQY2A"

[[links]]
kind = "blocked-by"
target = "01MAP537ADHKRTXH9XE9D88Z88"

[[links]]
kind = "blocked-by"
target = "01MAP539Q018TDKNT0P14YHZR5"

[[acceptance]]
text = "An open and a shorted probe switch the heater off; one second of `stuck_low` on the sensor bus leaves its control running; a power cut in a store of the settings gives the old or the new settings, never a mix. Each test fails when the matching line is taken out."
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.

Red test: qz::flight_tests::grow_node_survives_its_faults.

heater_trip of today holds the probe at 0.25 V and counts no edge: it passes also when the program never starts. Demand a sign of life in each test, for example the heater on in the good case.
