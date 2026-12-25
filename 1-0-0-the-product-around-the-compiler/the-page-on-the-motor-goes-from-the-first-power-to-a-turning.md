+++
id = "01MAP55FWSJ6YME13TF2X3VZA0"
title = "The page on the motor goes from the first power to a turning shaft in a safe order"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:33Z"
updated = "2026-12-25T08:30:33Z"
idempotency_key = "plan-1-0-D-211"
aliases = ["plan D-211"]
labels = ["1.0", "area-d", "creates:docs/tutorial/10_motor.md"]
scope = ["docs/tutorial/10_motor.md"]

[[links]]
kind = "blocked-by"
target = "01MAP537KVHVJA3HZ3A747YK09"

[[links]]
kind = "blocked-by"
target = "01MAP53A9TK97A0E73QNAV8EE1"

[[acceptance]]
text = "Supply with a current limit, gates without a motor, one phase, zero of the encoder, first torque, ramp. Each step says what one should measure and when to switch off. It names what the tests cannot show."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: lithos 14.5.

Red test: tools/tests/test_run_page.py::test_the_page_on_the_motor.

Rulings: D-Q9 (docs/spec/quartzite/1.0/RULINGS.md).
