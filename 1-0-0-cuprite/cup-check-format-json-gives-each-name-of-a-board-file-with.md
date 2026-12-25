+++
id = "01MAP557DC2ACC49YPQ2SBN8BH"
title = "`cup check --format json` gives each name of a board file with its place and what it stands for"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:25Z"
updated = "2026-12-25T08:30:25Z"
idempotency_key = "plan-1-0-U-062"
aliases = ["plan U-062"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/names_json.rs"]
scope = ["crates/cuprite/cup/src/check.rs", "crates/cuprite/cuprite-board/src/**", "crates/cuprite/cup/tests/names_json.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[acceptance]]
text = "For each part, net, supply and port the JSON has file, line and column; a net has its pins with their functions, its pull and its safe level. The editor server finds from a use in the program the line in the board file; a test does this for `board.led` of blinky."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: cuprite page 03; page 22.

Red test: cup::names_json::a_net_knows_its_line.

For D-065 and D-066: go to the definition across the border between program and board.
