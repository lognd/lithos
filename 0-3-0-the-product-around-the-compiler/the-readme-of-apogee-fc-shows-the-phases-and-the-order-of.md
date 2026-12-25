+++
id = "01MAP53P7QA6D8X7MAP2H69XWP"
title = "The README of apogee_fc shows the phases and the order of the tests on the ground"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:34Z"
updated = "2026-12-25T08:29:34Z"
idempotency_key = "plan-1-0-D-136"
aliases = ["plan D-136"]
labels = ["1.0", "area-d"]
scope = ["examples/apogee_fc/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP53D90CVA2AKNEBQCN6RSK"

[[links]]
kind = "blocked-by"
target = "01MAP53FPVK69RCM4XP1HHKNTS"

[[acceptance]]
text = "A table has each phase with what starts it and what may fire in it. The order on the ground is: bench supply, lamps in place of igniters, log, then a flight without a charge. It says that the program never flew. The page runner types its commands."
bound = false
+++

Part of: apogee_fc finds the top of its flight and fires each channel once.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_readme_of_apogee_fc.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).
