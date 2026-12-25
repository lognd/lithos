+++
id = "01MAP53A9TK97A0E73QNAV8EE1"
title = "The README of bldc_esc leads from the parts to a turning motor"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:22Z"
updated = "2026-12-25T08:29:22Z"
idempotency_key = "plan-1-0-D-117"
aliases = ["plan D-117"]
labels = ["1.0", "area-d"]
scope = ["examples/bldc_esc/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP5327SCZYV2NGBHX5J0AB7"

[[acceptance]]
text = "It names supply, motor and wiring, the order of the first start with a current-limited supply, what each test shows and does not show, and when the program stops by itself. The page runner types its commands."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_readme_of_bldc_esc.

Rulings: D-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

Say plainly that no board of this design was built for 1.0.
