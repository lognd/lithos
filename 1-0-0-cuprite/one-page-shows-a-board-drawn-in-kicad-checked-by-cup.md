+++
id = "01MAP558K6HJJ5H01S8WZ3R19J"
title = "One page shows a board drawn in KiCad checked by cup"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:26Z"
updated = "2026-12-25T08:30:26Z"
idempotency_key = "plan-1-0-U-253"
aliases = ["plan U-253"]
labels = ["1.0", "area-u", "creates:docs/kicad.md", "creates:crates/cuprite/cup/tests/docs.rs"]
scope = ["docs/kicad.md", "crates/cuprite/cup/tests/docs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5526M2W7F3T8J11ZYRS9H"

[[acceptance]]
text = "From an existing schematic: the command that writes the netlist, the first run with its open rows, the fields that close them, one mistake that cup finds, and how the .cup is written when the program needs it; every output on the page is produced by a test."
bound = false
+++

Part of: The documents of cuprite say what 1.0 does and nothing else.

Rules: 7.20.

Red test: cup::docs::the_kicad_page_prints_what_cup_prints.

Use the schematic of blink_board, drawn by us, so that no licence stands in the way. Name what KiCad already checks (its own ERC) and what it cannot: numbers.
