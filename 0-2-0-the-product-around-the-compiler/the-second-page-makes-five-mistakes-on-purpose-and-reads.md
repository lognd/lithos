+++
id = "01MAP51Q8MK2C4VTT3Z5TTDG00"
title = "The second page makes five mistakes on purpose and reads what lithos says"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:30Z"
updated = "2026-12-25T08:28:30Z"
idempotency_key = "plan-1-0-D-203"
aliases = ["plan D-203"]
labels = ["1.0", "area-d", "creates:docs/tutorial/02_mistakes.md"]
scope = ["docs/tutorial/02_mistakes.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTW2YF6S6AHAR1KJZYVY"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP505FTBR52RAMXVNADGVED"

[[acceptance]]
text = "A net that does not exist, a missing `;`, `delay(500)`, a pin that two parts drive, a duty without its sign `%`. Each is shown with its message, explained in one sentence and repaired."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: lithos 4.11.

Red test: tools/tests/test_run_page.py::test_the_page_of_mistakes.

Take the texts from the tool, never from memory: the page runner compares them.
