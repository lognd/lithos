+++
id = "01MAP55M9098T7H7BZBR73HQCD"
title = "quad_fc keeps its attitude as a quaternion and is right beyond 45 degrees of tilt"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:38Z"
updated = "2026-12-25T08:30:38Z"
idempotency_key = "plan-1-0-D-128"
aliases = ["plan D-128"]
labels = ["1.0", "area-d", "creates:tools/quad_reference.py"]
scope = ["examples/quad_fc/firmware/**", "tools/quad_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP5356FMH91G4GSVWSRBE97"

[[links]]
kind = "blocked-by"
target = "01MAP54ZWN775W8ASK5DEGWHDN"

[[acceptance]]
text = "On a computed flight with a full roll and a full loop the attitude stays within 3 degrees; the two-angle filter fails on the same table. The tests of the program pass as before, and the report shows that the rate loop keeps its deadline."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 14.5.

Red test: examples/quad_fc/firmware/tests/attitude.qz.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Ruled for M5. A veteran judges a flight controller by this point first.
