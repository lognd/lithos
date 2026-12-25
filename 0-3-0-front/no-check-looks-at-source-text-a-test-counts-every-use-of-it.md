+++
id = "01MAP5340HZ2RV3423RMYB6W6B"
title = "No check looks at source text: a test counts every use of it and the count is zero"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:29:16Z"
updated = "2026-12-25T08:29:16Z"
idempotency_key = "plan-1-0-F-046"
aliases = ["plan F-046"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/qz/src/workspace.rs", "crates/quartzite/qz/src/select.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NNNFC3R0T9RJKBT9SK5"

[[links]]
kind = "blocked-by"
target = "01MAP50R13M239MF5CHRAEVW6M"

[[links]]
kind = "blocked-by"
target = "01MAP515FVP8595677K0XSQJTA"

[[links]]
kind = "blocked-by"
target = "01MAP52PN80TB8X9DKZBN6VJV0"

[[acceptance]]
text = "A test fails when a file of quartzite-front or qz, other than the printer of messages, cuts text out of a source. `carry_uses` of qz/src/workspace.rs and the line scans of select.rs read the `use` lines from the tree."
bound = false
+++

Part of: The checks of quartzite read the tree and never the text.

Rules: lithos 13.4.

Red test: quartzite-front::freeze::no_reader_cuts_source_text.

Without the gate the next form comes back as a scan. Search for `.text(self.src)`, `.lines()`, `split_once` and `find(` in both crates.
