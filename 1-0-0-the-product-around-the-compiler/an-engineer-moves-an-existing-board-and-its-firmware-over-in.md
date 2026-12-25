+++
id = "01MAP55TT080JP0GD4KBTNJP3E"
title = "An engineer moves an existing board and its firmware over in steps that can stop anywhere"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:44Z"
updated = "2026-12-25T08:46:16Z"
idempotency_key = "plan-1-0-D-226"
aliases = ["plan D-226"]
labels = ["1.0", "area-d", "creates:docs/moving_a_project.md"]
scope = ["docs/moving_a_project.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP51EWWZHMX3VMZ14WFF6GH"

[[links]]
kind = "blocked-by"
target = "01MAP5526M2W7F3T8J11ZYRS9H"

[[links]]
kind = "blocked-by"
target = "01MAP55DDQ8DRMCJRW3ZY4YYMZ"

[[links]]
kind = "blocked-by"
target = "01MAP5XFF82TSS15DQSRQEY9MK"

[[acceptance]]
text = "Is the chip known; the drawing from KiCad checked; the board file; the first image beside the old one; one peripheral after the other; C code that stays; CI. Each step says what one has gained if one stops there, and what cannot come along: an RTOS, C interrupt handlers, USB, radio."
bound = false
+++

Part of: Whoever knows C, embedded Rust or an existing board finds a page that starts there.

Rules: lithos 1.6.

Red test: tools/tests/test_run_page.py::test_the_page_on_moving.

The second half of WALKTHROUGH.md is the outline. Say in the first lines that 1.0 knows four processors and what a chip file for a fifth takes.
