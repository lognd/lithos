+++
id = "01MAP52MMCMR1GWHXJPS8E10ST"
title = "A thermistor in a divider gives the program a temperature, never a fixed ratio"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:00Z"
updated = "2026-12-25T08:45:50Z"
idempotency_key = "plan-1-0-U-076"
aliases = ["plan U-076"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/src/transfer.rs", "crates/cuprite/cuprite-board/src/chain.rs", "crates/cuprite/cuprite-board/tests/chain.rs", "crates/quartzite/quartzite-front/src/board/transfer.rs", "examples/grow_node/pkgs/lib.grow/facets.cupp", "examples/grow_node/board/grow_node.cup"]

[[links]]
kind = "blocked-by"
target = "01MAP52EX1PKXJXE9B3T1D5HDC"

[[links]]
kind = "blocked-by"
target = "01MAP5X123VXDKJXZWVR8WN4D9"

[[acceptance]]
text = "The table of the data sheet stands in the part file; the netlist of grow_node carries for `t_heater` one row for each temperature of the table with the range of the ratio, where it says one half at every temperature today; `r:` on a part of class thermistor is refused; a reading outside the table is an outcome, not a temperature."
bound = false
+++

Part of: The buses and sensors of a board fit each other and the program.

Rules: 7.3 ntc (N14-C129); 7.5 Sense chains.

Red test: cuprite-board::chain::a_thermistor_chain_has_a_table_not_a_ratio.

Rulings: U-Q16 (docs/spec/quartzite/1.0/RULINGS.md).

The part file ntc_10k writes `r: 10kohm +/- 1%`, its value at 25 degC, and transfer.rs believes it: the heater interlock of grow_node rests on a false fact. Between two rows the resistance lies between their ends.
