+++
id = "01MAP51GNT8F741B6TNMVDRS3K"
title = "The page on printing sends a text and a count and reads them with `lithos console`"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:23Z"
updated = "2026-12-25T08:28:23Z"
idempotency_key = "plan-1-0-D-205"
aliases = ["plan D-205"]
labels = ["1.0", "area-d", "creates:docs/tutorial/04_print.md"]
scope = ["docs/tutorial/04_print.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZKCTPT4CDKANN778QGCX"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP513GF35VCEJ6T49K0J4EQ"

[[acceptance]]
text = "The program prints, the console shows it, a wrong speed shows rubbish on purpose, and the page says why. A last step prints the reset cause after the reset button."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: quartzite 19.1.

Red test: tools/tests/test_run_page.py::test_the_page_on_printing.

Rulings: D-Q6 (docs/spec/quartzite/1.0/RULINGS.md).
