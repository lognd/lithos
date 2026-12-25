+++
id = "01MAP560QTGHZS6CBS1KTV03Y9"
title = "A program is stopped and looked into with GDB, and one page shows how"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:51Z"
updated = "2026-12-25T08:30:51Z"
idempotency_key = "plan-1-0-D-227"
aliases = ["plan D-227"]
labels = ["1.0", "area-d", "creates:docs/debugging.md"]
scope = ["docs/debugging.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP519QXEB55ZV31NXT654VB"

[[links]]
kind = "blocked-by"
target = "01MAP53CMC19VXVNNAPHEYP7WZ"

[[links]]
kind = "blocked-by"
target = "01MAP55EYZB2C6WSQD9DTC6KEY"

[[acceptance]]
text = "With a probe on the Nucleo: stop at a line of a task, step, print a `static` and a shared value with its unit, look at the stack after a fault. A test runs the same GDB commands against the emulator."
bound = false
+++

Part of: Whoever knows C, embedded Rust or an existing board finds a page that starts there.

Rules: quartzite 29.5.

Red test: tools/tests/test_run_page.py::test_the_page_on_gdb.
