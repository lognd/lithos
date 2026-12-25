+++
id = "01MAP534KBVFWBHEZJ313V6N11"
title = "Supply pins of one part that belong together are powered together"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:16Z"
updated = "2026-12-25T08:29:16Z"
idempotency_key = "plan-1-0-U-058"
aliases = ["plan U-058"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/states.rs"]
scope = ["conformance/cuprite/C52101_rail_group_split/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "examples/grow_node/pkgs/lib.st/facets.cupp", "crates/cuprite/cuprite-board/src/states.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCCG3R0JK09Y1BQSAKGB"

[[links]]
kind = "blocked-by"
target = "01MAP50SJCJP6H218JP2HPZSSQ"

[[acceptance]]
text = "vdd and vdda from two ports that can be unplugged apart are C52101 at the second supply; both from one supply, or one behind a ferrite bead, pass; vbat of the G474 on a cell of its own passes, because its part file leaves vbat out of the group."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.3 rail_groups; 7.5 facet rules.

Red test: conformance/cuprite/C52101_rail_group_split.

Codes: C52101.

Rulings: U-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

The fixture file of the CEU6 puts vbat into the group `vdd`: wrong for the real part, which keeps its clock running from vbat alone. grow_node is the board that shows it.
