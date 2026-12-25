+++
id = "01MAP53BR648AKAH880PS12C04"
title = "A fix that is one replacement carries the edit, and applying the edit removes the message"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:29:24Z"
updated = "2026-12-25T08:29:24Z"
idempotency_key = "plan-1-0-F-057"
aliases = ["plan F-057"]
labels = ["1.0", "area-f", "creates:crates/quartzite/qz/tests/first_mistakes.rs"]
scope = ["crates/regolith/regolith-diag/src/render.rs", "crates/regolith/regolith-syntax/src/diag.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/first_mistakes.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTABTMDFJPGTBV9K0DTG"

[[links]]
kind = "blocked-by"
target = "01MAP536E8D6DG0JTEMEGX6N8M"

[[acceptance]]
text = "For each first mistake whose fix is one replacement, the JSON holds `replace` with line, column and text. The test applies each edit and runs `qz check` again: that message is gone and no new one has come."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1 (JSON); 13.11.

Red test: qz::first_mistakes::an_applied_edit_removes_its_message.

`FixIt.replace` exists and no crate of quartzite fills it. The editor server of area D offers these edits; text and JSON keep the same fix.
