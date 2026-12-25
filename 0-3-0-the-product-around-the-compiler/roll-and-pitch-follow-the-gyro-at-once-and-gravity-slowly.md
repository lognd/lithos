+++
id = "01MAP52R3WNQPW4XYCPNA8GG0K"
title = "Roll and pitch follow the gyro at once and gravity slowly"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:03Z"
updated = "2026-12-25T08:29:03Z"
idempotency_key = "plan-1-0-D-123"
aliases = ["plan D-123"]
labels = ["1.0", "area-d", "creates:tools/quad_reference.py"]
scope = ["examples/quad_fc/firmware/**", "tools/quad_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP5259DM6KM5Q45DNTQ36F6"

[[links]]
kind = "blocked-by"
target = "01MAP52HC8TAMVQ6R9BVZBRT53"

[[links]]
kind = "blocked-by"
target = "01MAP52JJVJACV0AJNX9NZMVDV"

[[acceptance]]
text = "A function takes rates, accelerations and the period and gives the two angles. Over a table of 10,000 steps from a computed flight with turns it stays within 2 degrees of the truth, and an acceleration that points 10 degrees wrong for 2 s moves it by less than 5."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 28.3.

Red test: examples/quad_fc/firmware/tests/attitude.qz.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The complementary filter needs the cross terms of the yaw rate, or a turn at 30 degrees of bank gives a wrong angle. The reference script integrates a rotation matrix in double precision. The quaternion comes in D-128.
