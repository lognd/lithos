+++
id = "01MAP53DJEN8C3MG0BQXHTQ707"
title = "Two tasks share a value, and the page shows what a lock is for and what it costs"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:25Z"
updated = "2026-12-25T08:29:25Z"
idempotency_key = "plan-1-0-D-208"
aliases = ["plan D-208"]
labels = ["1.0", "area-d", "creates:docs/tutorial/07_two_tasks.md"]
scope = ["docs/tutorial/07_two_tasks.md"]

[[links]]
kind = "blocked-by"
target = "01MAP51A10D90DR9S3NBV30CMW"

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[links]]
kind = "blocked-by"
target = "01MAP5270KARRM0X0HG9N0AEV2"

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[acceptance]]
text = "A task measures, another prints. The page writes the shared value without a lock and shows the refusal, then with one and shows the two times in the report. It then lets a pin edge start a task and shows its row."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: quartzite 21.1, 22.1.

Red test: tools/tests/test_run_page.py::test_the_page_on_two_tasks.
