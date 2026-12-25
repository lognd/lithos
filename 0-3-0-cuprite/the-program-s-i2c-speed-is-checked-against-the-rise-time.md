+++
id = "01MAP5311KXQG0V1KG8C352KD6"
title = "The program's I2C speed is checked against the rise time that the pulls of the board give"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:13Z"
updated = "2026-12-25T08:29:13Z"
idempotency_key = "plan-1-0-U-072"
aliases = ["plan U-072"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/pull_rise.rs", "crates/cuprite/cuprite-board/tests/pull_rise.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "examples/grow_node/board/grow_node.cup", "crates/quartzite/quartzite-front/src/board/mod.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "cup writes `i2c_bus.i2c1.rise` for each bus; on grow_node 4.7 kohm, five parts of 10 pF and 40 pF of trace give at most 362 ns: qz refuses 400 kHz (300 ns) with C51002 and takes 100 kHz; with 2.2 kohm 400 kHz passes; a bus net without a `parasitic` line is an open row that names the net."
bound = false
+++

Part of: The buses and sensors of a board fit each other and the program.

Rules: 7.5 E10.

Red test: cuprite-board::pull_rise::the_netlist_carries_the_rise_time_of_each_bus.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

qz already reads this field (board/mod.rs, i2c_buses) and no tool writes it. The program picks the speed, so `rise_time_max` in the part file of the processor goes.
