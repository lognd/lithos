+++
id = "01MAP5604PWW6TCMFVXBE1R1HN"
title = "The editor lays out a file as `lithos fmt` does"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:50Z"
updated = "2026-12-25T08:30:50Z"
idempotency_key = "plan-1-0-D-064"
aliases = ["plan D-064"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-lsp/**"]
scope = ["crates/lithos/lithos-lsp/**"]

[[links]]
kind = "blocked-by"
target = "01MAP51G22STB83WPZGJ6D9FWW"

[[links]]
kind = "blocked-by"
target = "01MAP54XMQJ6DPC7MCGXE9339S"

[[acceptance]]
text = "For every source file of the examples the edits of `format document` give the bytes of `lithos fmt`. A file with a syntax error stays as it is."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 3.2.

Red test: lithos-lsp::dialogue::format_gives_the_bytes_of_fmt.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Call regolith-syntax::fmt in the server, no second process.
