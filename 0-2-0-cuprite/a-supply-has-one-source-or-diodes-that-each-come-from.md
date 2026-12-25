+++
id = "01MAP50SJCJP6H218JP2HPZSSQ"
title = "A supply has one source, or diodes that each come from another supply"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:27:59Z"
updated = "2026-12-25T08:27:59Z"
idempotency_key = "plan-1-0-U-052"
aliases = ["plan U-052"]
labels = ["1.0", "area-u", "creates:conformance/cuprite/C50401_rail_source__resistor_between_rails"]
scope = ["crates/cuprite/cuprite-board/src/rail_source.rs", "conformance/cuprite/C50401*/**", "examples/grow_node/board/grow_node.cup", "crates/cuprite/cuprite-board/tests/corpus.rs", "conformance/cuprite/C50401_rail_source__resistor_between_rails"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z499VT0QEGC756GM5NWJ"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "A resistor, inductor, fuse, switch, FET or bipolar transistor between two supplies that `from` does not name is C50401 at the part (accepted today); `from [d1.k, d2.k]` with both anodes on supplies passes; a diode beside a direct port is refused; a connector position without a port feeds nothing, so `vbat_cell` of grow_node gets a port; the 3 stub cases are full."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.3 Conduction paths; 7.5 E4.

Red test: conformance/cuprite/C50401_rail_source__resistor_between_rails.

Codes: C50401.

Rulings: U-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

Start: source_of and anodes_on_rails (rail_source.rs). Defects: 0.5 A through a resistor into a USB port (135), a PNP between supplies seen by no rule (136), 14,412 of 41,126 harmful supplies pass (17).
