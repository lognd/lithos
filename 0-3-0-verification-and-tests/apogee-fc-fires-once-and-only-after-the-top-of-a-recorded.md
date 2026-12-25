+++
id = "01MAP53EGNVBEPJM1PGW6PEWBF"
title = "apogee_fc fires once and only after the top of a recorded flight, also with a power cut"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:26Z"
updated = "2026-12-25T08:29:26Z"
idempotency_key = "plan-1-0-V-052"
aliases = ["plan V-052"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/flight_tests.rs"]
scope = ["examples/apogee_fc/firmware/tests/**", "crates/quartzite/qz/tests/flight_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51620WE9B0M4MM7B0XEYA"

[[links]]
kind = "blocked-by"
target = "01MAP52WQ66K7MJZABFJ8HZH2B"

[[links]]
kind = "blocked-by"
target = "01MAP535G7WXH1S2N1KBRDZVBE"

[[links]]
kind = "blocked-by"
target = "01MAP5370KS963TZJSCYAMBRRQ"

[[acceptance]]
text = "With the recording `flight_1.csv` the fire pin of channel a rises once, within 1 s after the highest sample, and never on the pad. The same holds with a power cut of 50 ms during the boost; a program that fires on one noisy sample fails."
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.

Red test: qz::flight_tests::apogee_fc_fires_once_after_the_top.

Make the recording with a script from the equations of a flight plus noise of a fixed seed; keep both files. The claim arm_before_fire is a second test: no fire pulse while the arm pin is low.
