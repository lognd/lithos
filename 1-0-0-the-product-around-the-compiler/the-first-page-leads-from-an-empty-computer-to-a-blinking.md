+++
id = "01MAP55FKDR9W0SEBXG6QKAABZ"
title = "The first page leads from an empty computer to a blinking LED, for three boards and three systems"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:33Z"
updated = "2026-12-25T08:30:33Z"
idempotency_key = "plan-1-0-D-202"
aliases = ["plan D-202"]
labels = ["1.0", "area-d", "creates:docs/tutorial/01_blink.md"]
scope = ["docs/tutorial/01_blink.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVDKXK8EXEJPFKKPH6TP"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP54DG5N0JVYHYZGQ9C7890"

[[links]]
kind = "blocked-by"
target = "01MAP54FKFTT50CKKKRZ9CDGPJ"

[[links]]
kind = "blocked-by"
target = "01MAP54H4023EQC410X9ACQ6FY"

[[links]]
kind = "blocked-by"
target = "01MAP551832ZHTYEB1NFK94DHE"

[[links]]
kind = "blocked-by"
target = "01MAP55345YT35HT5T9N4DNZWD"

[[acceptance]]
text = "For each of the nine pairs the page has the lines to type, what one sees, and what to do when one sees something else: no drive, no port, a warning of the system. One pair fills at most two screens. The page runner types all that needs no board."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: lithos 1.7.

Red test: tools/tests/test_run_page.py::test_the_first_page.

Rulings: D-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

WALKTHROUGH.md of the plan lists each step and each way to get stuck. A new Nucleo and a new Uno blink already with the program of the maker: the first change (100 ms) proves that it is the reader's own.
