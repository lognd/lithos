+++
id = "01MAP5370KS963TZJSCYAMBRRQ"
title = "A test drives the quantity that a sensor measures, as a constant, a step or a recording"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:19Z"
updated = "2026-12-25T08:29:19Z"
idempotency_key = "plan-1-0-V-048"
aliases = ["plan V-048"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/bus_part.rs", "creates:crates/quartzite/qz/tests/flight_tests.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/qz/src/runner.rs", "crates/quartzite/quartzite-world/src/bus_part.rs", "crates/quartzite/qz/tests/flight_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[links]]
kind = "blocked-by"
target = "01MAP52902PDVMASDG0YMVB7FG"

[[acceptance]]
text = '`drive board.u_baro_a.pressure: trace("flight_1.csv")` feeds the model of the part, which turns it into raw counts; between two samples the value runs in a straight line. A column with the wrong unit in its header, or a time that goes back, is refused at that line of the file.'
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.4; lithos 11.2.

Red test: qz::flight_tests::a_recorded_pressure_reaches_the_program.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The hash of the recording goes into the result and into the release folder, or a changed file changes a verdict without a trace. 20 minutes at 100 Hz are 120000 lines: read the file once.
