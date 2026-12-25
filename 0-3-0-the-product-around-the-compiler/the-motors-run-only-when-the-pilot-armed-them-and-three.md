+++
id = "01MAP5356FMH91G4GSVWSRBE97"
title = "The motors run only when the pilot armed them, and three troubles end the flight"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:17Z"
updated = "2026-12-25T08:29:17Z"
idempotency_key = "plan-1-0-D-126"
aliases = ["plan D-126"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/quad_parts.rs"]
scope = ["examples/quad_fc/**", "crates/quartzite/qz/tests/quad_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52H292NJ0XD55PK2N18Z2"

[[links]]
kind = "blocked-by"
target = "01MAP52QGYXZHCWHJ0KMJ2JE05"

[[links]]
kind = "blocked-by"
target = "01MAP52S8AXND1Y6SQ18QM973B"

[[links]]
kind = "blocked-by"
target = "01MAP52XA5KGZ05V3VM668TKSG"

[[links]]
kind = "blocked-by"
target = "01MAP52XKCFH6211B1GJBDY7D0"

[[links]]
kind = "blocked-by"
target = "01MAP52Z0KF2AF3QR7CNGD0KR8"

[[acceptance]]
text = "`off`, `armed` and `failsafe` are modes. Arming asks for low throttle, less than 10 degrees of tilt and a good battery. A lost receiver for 500 ms, a lost gyro or a low battery lead to `failsafe`: the thrust goes down over 2 s and then to zero. Only disarming leaves it. firmware/gaps is gone."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 20.6, 10.1.

Red test: qz::quad_parts::each_trouble_ends_with_all_motors_at_zero.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The tests of the whole program (arming, roll response, lost radio, low battery) are area V and wait for this ticket. A battery sags under load: judge it over 1 s.
