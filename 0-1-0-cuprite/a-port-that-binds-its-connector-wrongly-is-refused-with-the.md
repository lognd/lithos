+++
id = "01MAP509Z241Q2Z4MFR1VAD0GD"
title = "A port that binds its connector wrongly is refused with the position or the role"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:43Z"
updated = "2026-12-25T08:27:43Z"
idempotency_key = "plan-1-0-U-019"
aliases = ["plan U-019"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "conformance/cuprite/C53115_port_pin_map/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "A required role without a position, a position the connector does not have, one position for two roles, and a bound position that is also written as a member of a net are C53115 at the port with the name; two joined positions for one role pass; exit 1, not 3."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.2 ports (N14-C60).

Red test: conformance/cuprite/C53115_port_pin_map.

Codes: C53115.

bind_ports (netlist.rs:527): an unknown position is R20201 today, a missing `pins` record and a role bound twice are `not built` with exit 3.
