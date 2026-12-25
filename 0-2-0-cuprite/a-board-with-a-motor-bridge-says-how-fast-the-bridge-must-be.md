+++
id = "01MAP511CY76NHM7XNWVZPQ424"
title = "A board with a motor bridge says how fast the bridge must be off after a fault"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:07Z"
updated = "2026-12-25T08:28:07Z"
idempotency_key = "plan-1-0-U-097"
aliases = ["plan U-097"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/rows.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "conformance/cuprite/C53813_hard_fault_row_missing/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = 'A board with `std.half_bridges` or `std.chopper` and no `require hard_fault: off(<bridge>) within <time> source ".."` is C53813 at the instance; the netlist carries the time for each bridge.'
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.3 CU-B2.

Red test: conformance/cuprite/C53813_hard_fault_row_missing.

Codes: C53813.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

rows.rs already checks the names inside require lines. `proved_by quartzite:..` on the line is not needed when qz reads the netlist.
