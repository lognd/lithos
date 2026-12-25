+++
id = "01MAP510VA1FAR5HG4G1VKZC1C"
title = "A current amplifier with swapped, shorted or foreign inputs is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:07Z"
updated = "2026-12-25T08:28:07Z"
idempotency_key = "plan-1-0-U-099"
aliases = ["plan U-099"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/chain.rs", "crates/cuprite/cuprite-board/tests/chain.rs", "docs/spec/CODES.md", "docs/spec/cuprite/7_18_diagnostics.md"]

[[acceptance]]
text = "On esc_a swapping the nets of drv.spa and drv.sna, tying both to one side of the shunt, or taking one from another shunt is refused at the chain and names the pins; the board as written passes; a shunt with four terminals must be read at its two sense terminals."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.5 Sense chains.

Red test: cuprite-board::chain::swapped_sense_pins_are_refused.

Rulings: U-Q17 (docs/spec/quartzite/1.0/RULINGS.md).

The text has no code for it (defect 102): with both inputs on one terminal the chain reads 0 A for ever. The roles csa_in_p, csa_in_n, force and kelvin stand in the part files.
