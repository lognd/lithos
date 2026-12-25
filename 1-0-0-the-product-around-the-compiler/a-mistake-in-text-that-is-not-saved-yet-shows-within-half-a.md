+++
id = "01MAP559T3BANQGBXVEWYNYMRR"
title = "A mistake in text that is not saved yet shows within half a second"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:27Z"
updated = "2026-12-25T08:30:27Z"
idempotency_key = "plan-1-0-D-062"
aliases = ["plan D-062"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-lsp/**"]
scope = ["crates/lithos/lithos-lsp/**"]

[[links]]
kind = "blocked-by"
target = "01MAP54XMQJ6DPC7MCGXE9339S"

[[links]]
kind = "blocked-by"
target = "01MAP556TAAWS6BQ6SF9EWYJFW"

[[acceptance]]
text = "The server checks a copy of the project in `.lithos/editor/` that holds the unsaved text. After 100 edits of esc.qz at five a second the last answer fits the last text and comes within 0.5 s of the pause. No file of the user is touched."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.1 regolith-lsp.

Red test: lithos-lsp::dialogue::unsaved_text_is_checked_in_a_copy.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

A run that is overtaken by a newer edit is stopped and its answer thrown away. Paths in the answers point into the copy: map them back.
