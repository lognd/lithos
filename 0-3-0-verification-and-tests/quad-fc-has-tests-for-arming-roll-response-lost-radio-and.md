+++
id = "01MAP53E7D1K7K7F1WKNPSAZ2R"
title = "quad_fc has tests for arming, roll response, lost radio and low battery that can fail"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:26Z"
updated = "2026-12-25T08:29:26Z"
idempotency_key = "plan-1-0-V-051"
aliases = ["plan V-051"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/flight_tests.rs"]
scope = ["examples/quad_fc/firmware/tests/**", "crates/quartzite/qz/tests/flight_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52B3DEESXGRKWX02Y199R"

[[links]]
kind = "blocked-by"
target = "01MAP52V9FSAFPD1TAMWF8M7V6"

[[links]]
kind = "blocked-by"
target = "01MAP52WQ66K7MJZABFJ8HZH2B"

[[links]]
kind = "blocked-by"
target = "01MAP5356FMH91G4GSVWSRBE97"

[[links]]
kind = "blocked-by"
target = "01MAP5370KS963TZJSCYAMBRRQ"

[[acceptance]]
text = "A roll of 10 degrees raises the two motors of the low side and lowers the other two. No radio frame for the time that the program states, or a low battery, ends in mode failsafe with all four duties at their safe value. Each test fails when its line is taken out of the program."
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.

Red test: qz::flight_tests::quad_fc_passes_and_each_test_can_fail.

No model of flight: the tests look at sign and limit of the answer, and more the program does not claim. battery_failsafe of today counts edges of an analogue pin and can never fail.
