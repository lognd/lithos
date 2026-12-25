+++
id = "01MAP5X5TJYJP69HW59EXKRNDN"
title = "The netlist carries the range of the voltage at each input of a converter"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:43:29Z"
updated = "2026-12-25T08:43:29Z"
idempotency_key = "plan-1-0-U-066"
aliases = ["plan U-066"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/net_range.rs"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/cuprite/cuprite-board/src/net_range.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z499VT0QEGC756GM5NWJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZWSVVZQ69R56M64F35PX"

[[acceptance]]
text = "On the motor board the wiper of the knob is 0 V to the supply, the output of a current amplifier 0 V to its supply with `beyond` at both ends, because the current that it measures may go on; behind the divider of adc_batt it is 1.48 V to 2.13 V; a net whose range cup cannot give has the reason in its row."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: 7.10; 12.2.

The judge is ref/ranges.py. The part file of an amplifier says that its output stops at its supplies.
