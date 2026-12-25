+++
id = "01MAP51A10D90DR9S3NBV30CMW"
title = "The page on the converter measures a battery and shows why the answer has two numbers"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:16Z"
updated = "2026-12-25T08:28:16Z"
idempotency_key = "plan-1-0-D-206"
aliases = ["plan D-206"]
labels = ["1.0", "area-d", "creates:docs/tutorial/05_battery.md"]
scope = ["docs/tutorial/05_battery.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEARBDVWGBGT00ZFYMF3"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[acceptance]]
text = "An AA cell between a pin and ground gives a line such as `1.52 +/- 0.01 V`. The page takes the second number apart: reference, converter, rounding. It then writes `if v.lo > 1.4V` and explains what `.lo` is for."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: quartzite 12.2.

Red test: tools/tests/test_run_page.py::test_the_page_on_the_converter.

Rulings: D-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Warn before the wiring: a cell the wrong way round, or more than 3.3 V, damages the pin. The bound is the point where people decide whether they trust the language.
