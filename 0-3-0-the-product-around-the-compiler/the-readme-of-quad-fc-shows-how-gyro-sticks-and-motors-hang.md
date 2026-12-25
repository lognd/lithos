+++
id = "01MAP53NY8XB24CH01ARN12FS4"
title = "The README of quad_fc shows how gyro, sticks and motors hang together"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:34Z"
updated = "2026-12-25T08:29:34Z"
idempotency_key = "plan-1-0-D-127"
aliases = ["plan D-127"]
labels = ["1.0", "area-d"]
scope = ["examples/quad_fc/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP5356FMH91G4GSVWSRBE97"

[[acceptance]]
text = "One drawing in text shows the tasks with their periods and the shared values between them; a table names each trouble and what the program does. It says that the program never flew. The page runner types its commands."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_readme_of_quad_fc.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).
