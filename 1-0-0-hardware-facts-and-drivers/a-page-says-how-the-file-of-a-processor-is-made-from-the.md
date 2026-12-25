+++
id = "01MAP5XFF82TSS15DQSRQEY9MK"
title = "A page says how the file of a processor is made, from the documents to the first blinking LED"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5XENDPDNAXQM0GCQNY1RN"
reporter = "logandapp"
created = "2026-12-25T08:43:39Z"
updated = "2026-12-25T08:43:39Z"
idempotency_key = "plan-1-0-H-020"
aliases = ["plan H-020"]
labels = ["1.0", "area-h", "creates:docs/a_processor_file.md", "creates:packages/lib.st/**"]
scope = ["docs/a_processor_file.md", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP5WMXN6ZN2JZNR3G5QYRDH"

[[links]]
kind = "blocked-by"
target = "01MAP5WSH1BJE9M6QYJWEG7THW"

[[links]]
kind = "blocked-by"
target = "01MAP5WY7FGC5B4WG2EMG7VAZ6"

[[acceptance]]
text = "The page makes the file of one more chip of a known family, the STM32G431 with 32 pins, line by line: memory, pins, clock row, vectors, the blocks it shares, the comparison with the file of the maker, the first image on the simulated board; each step shows the message that comes when it is left out; CI builds the file of the page."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1b.

Red test: tools/tests/test_run_page.py::test_the_page_on_processor_files.

~BTNJP3E (D-226) links to it. Say in the first lines what is possible: another chip with a known core and known blocks is a day of work, a block that std does not know needs its own block file, a new core cannot be done from outside.
