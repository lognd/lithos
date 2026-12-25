+++
id = "01MAP55ZVBFBKXGQ3CX7MZ8G9Q"
title = "A fix that a message carries is one keystroke away in the editor"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:50Z"
updated = "2026-12-25T08:30:50Z"
idempotency_key = "plan-1-0-D-063"
aliases = ["plan D-063"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-lsp/**"]
scope = ["crates/lithos/lithos-lsp/**"]

[[links]]
kind = "blocked-by"
target = "01MAP53BR648AKAH880PS12C04"

[[links]]
kind = "blocked-by"
target = "01MAP54XMQJ6DPC7MCGXE9339S"

[[acceptance]]
text = "For `on = !on;` the server offers one action with the edit that stands in the JSON of the message; applied, the next answer has no such message. The test does this for each of the 74 first mistakes that has an edit."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.1 regolith-lsp.

Red test: lithos-lsp::dialogue::each_edit_of_a_message_can_be_applied.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).
