+++
id = "01MAP54XMQJ6DPC7MCGXE9339S"
title = "An editor gets the answers of `lithos check` with code, place and sentence"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:15Z"
updated = "2026-12-25T08:30:15Z"
idempotency_key = "plan-1-0-D-061"
aliases = ["plan D-061"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-lsp/**"]
scope = ["crates/lithos/lithos-cli/src/**", "Cargo.toml", "crates/lithos/lithos-lsp/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZPR5M686M8ZZH9RCQ551"

[[acceptance]]
text = "A script opens examples/blinky through `lithos lsp` with one mistake in it. The diagnostics have the code, sentence and place that `lithos check` prints, with columns counted as editors do (UTF-16), and they are gone after the repair."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.1 regolith-lsp.

Red test: lithos-lsp::dialogue::a_mistake_shows_and_goes.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

One server for both languages. It starts cup and qz as the command does and reads their JSON lines. The messages of the protocol that are needed are about ten, written by hand on serde_json.
