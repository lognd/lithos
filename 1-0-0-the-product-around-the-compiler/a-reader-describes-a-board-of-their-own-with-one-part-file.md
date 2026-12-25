+++
id = "01MAP55BM6JWEMSX87HEJEM8K6"
title = "A reader describes a board of their own with one part file and runs the first program on it"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:29Z"
updated = "2026-12-25T08:30:29Z"
idempotency_key = "plan-1-0-D-212"
aliases = ["plan D-212"]
labels = ["1.0", "area-d", "creates:docs/tutorial/11_own_board.md"]
scope = ["docs/tutorial/11_own_board.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZV4CHDYKMZ2EA3B62MY3"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP5566ZHQEDX4KDGSMEND09"

[[links]]
kind = "blocked-by"
target = "01MAP5589TEXBCV9JAGKKNQG82"

[[links]]
kind = "blocked-by"
target = "01MAP558K6HJJ5H01S8WZ3R19J"

[[acceptance]]
text = "From `lithos new --mcu` to a board with an LED, a button and a sensor. The page fills each open row, writes one part file from a data sheet, exports the netlist to KiCad and ends with the six line program on it. Two boards that would fail are shown with their refusals."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: lithos 1.7; cuprite 7.3.

Red test: tools/tests/test_run_page.py::test_the_page_on_an_own_board.
