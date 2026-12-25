+++
id = "01MAP55BAHH4MVNXE50237FKW5"
title = "The editor goes from a name to its declaration, also into the board and into std"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:29Z"
updated = "2026-12-25T08:30:29Z"
idempotency_key = "plan-1-0-D-065"
aliases = ["plan D-065"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-lsp/**"]
scope = ["crates/lithos/lithos-lsp/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z04N2TPWFFH7NHW6D33C"

[[links]]
kind = "blocked-by"
target = "01MAP54XMQJ6DPC7MCGXE9339S"

[[links]]
kind = "blocked-by"
target = "01MAP5573VZMB63KHXPWCEC3M5"

[[links]]
kind = "blocked-by"
target = "01MAP557DC2ACC49YPQ2SBN8BH"

[[acceptance]]
text = "From `board.led` in blink.qz it goes to the net in the board file, from `pid` to its file of std.control, from the task named on a run line to the task. Files that come from inside the program are opened read-only from `.lithos/packages/`."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.1 regolith-lsp.

Red test: lithos-lsp::dialogue::a_net_leads_into_the_board_file.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).
