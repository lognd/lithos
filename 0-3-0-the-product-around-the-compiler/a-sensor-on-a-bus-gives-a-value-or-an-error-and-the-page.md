+++
id = "01MAP53DW1V69PMJZNP98NJP1Y"
title = "A sensor on a bus gives a value or an error, and the page answers both"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:26Z"
updated = "2026-12-25T08:29:26Z"
idempotency_key = "plan-1-0-D-209"
aliases = ["plan D-209"]
labels = ["1.0", "area-d", "creates:docs/tutorial/08_sensor.md"]
scope = ["docs/tutorial/08_sensor.md"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP535SV2NNXRJ26ZYG949MG"

[[acceptance]]
text = "A temperature sensor on two wires: value, missing sensor, wrong check byte. `orelse`, `catch` and `try` each get one program and the sentence when to take which. The part file of the sensor is shown with the page of its data sheet."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: quartzite 12.3, 23.1.

Red test: tools/tests/test_run_page.py::test_the_page_on_a_sensor.

The sensor is the one of grow_node, on a small board for a few dollars.
