+++
id = "01MAP5589TEXBCV9JAGKKNQG82"
title = "One page shows how a part file is made from a data sheet in twenty minutes"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:26Z"
updated = "2026-12-25T08:30:26Z"
idempotency_key = "plan-1-0-U-252"
aliases = ["plan U-252"]
labels = ["1.0", "area-u", "creates:docs/part_files.md", "creates:crates/cuprite/cup/tests/docs.rs"]
scope = ["docs/part_files.md", "crates/cuprite/cup/tests/docs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP500QDJT29V6F07FXMN8SJ"

[[acceptance]]
text = "The page makes the file of one real linear regulator line by line, with the page of the data sheet for each number, and says which rule asks for which line; the file on the page is the file a test checks; a file with only a name and pins is legal, and the page shows its open rows."
bound = false
+++

Part of: The documents of cuprite say what 1.0 does and nothing else.

Rules: 7.3b.

Red test: cup::docs::the_part_file_of_the_page_reads.

This is the work every user does first and the largest barrier: a user has parts that we do not ship. Name the five facts that matter most: limits, currents, levels, pads, leakage.
