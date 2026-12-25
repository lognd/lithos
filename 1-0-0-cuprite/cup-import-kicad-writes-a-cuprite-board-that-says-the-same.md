+++
id = "01MAP55DDQ8DRMCJRW3ZY4YYMZ"
title = "`cup import kicad` writes a cuprite board that says the same as the schematic"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:31Z"
updated = "2026-12-25T08:30:31Z"
idempotency_key = "plan-1-0-U-176"
aliases = ["plan U-176"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/cup_out.rs", "creates:crates/cuprite/cup/src/import.rs"]
scope = ["crates/cuprite/cup/src/main.rs", "crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-interchange/src/cup_out.rs", "crates/cuprite/cup/src/import.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54WAEJJ38YW11WAAQQYP3"

[[acceptance]]
text = "The written .cup reads, exports to a netlist with the same pads on the same nets, and asks for each missing fact in a comment at its place; names of nets become legal words by one stated rule; an existing file is never written over; references stay as they were by a `refdes` block."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.21 (skeleton importer).

Red test: cup::cli::an_imported_board_exports_the_same_nets.

Rulings: U-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

One use, then the .cup is the source. Order of the text: ports, supplies, then parts by reference. Test it as a round trip on all 13 boards: export, import, export.
