+++
id = "01MAP4ZWSVVZQ69R56M64F35PX"
title = "The netlist carries the voltage range of each supply in each power mode"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:30Z"
updated = "2026-12-25T08:27:30Z"
idempotency_key = "plan-1-0-U-132"
aliases = ["plan U-132"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/quartzite/quartzite-front/src/board/mod.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[acceptance]]
text = "On the battery board v3v3 is 3.22 V to 3.366 V and vbat is 3.0 V to 4.2 V in `run`; a supply that is off in a mode is written `off`; qz offers the range to a program that turns ADC counts into volts."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: 7.17; 7.10.

Red test: cuprite-board::netlist::the_supply_ranges_are_in_the_netlist.

The ranges come from ~G67W2EY (U-053) and ~NQQA7JE (U-057) (source and regulator), after the drop over `z_src` of a port. Units are written as the other fields write them.
