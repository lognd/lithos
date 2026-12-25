+++
id = "01MAP537KVHVJA3HZ3A747YK09"
title = "The page on control closes the current loop of a motor and shows a wrong gain going wild"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:19Z"
updated = "2026-12-25T08:29:19Z"
idempotency_key = "plan-1-0-D-210"
aliases = ["plan D-210"]
labels = ["1.0", "area-d", "creates:docs/tutorial/09_control.md"]
scope = ["docs/tutorial/09_control.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP50Y1TCBE7TCAA7WCJFQHW"

[[links]]
kind = "blocked-by"
target = "01MAP514BVD5ZQ72MRM63TWTH7"

[[links]]
kind = "blocked-by"
target = "01MAP5195Q7NV8DBXXJ3EHBGYY"

[[acceptance]]
text = "The reader runs the loop on the simulated motor with gains that are too high, sees the current swing in the waveform and the test fail, computes the right ones from resistance and inductance, and sees the test pass."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: lithos 4.12, 14.5.

Red test: tools/tests/test_run_page.py::test_the_page_on_control.

The wrong gains are the ones that this repository had: 0.8[V/A] and 1200[V/(A*s)] at 24 V.
