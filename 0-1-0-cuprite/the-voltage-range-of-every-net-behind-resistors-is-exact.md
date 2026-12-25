+++
id = "01MAP4Z670VC56WTJNCEZSQQGG"
title = "The voltage range of every net behind resistors is exact"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:07Z"
updated = "2026-12-25T08:27:07Z"
idempotency_key = "plan-1-0-U-051"
aliases = ["plan U-051"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/solve.rs", "creates:crates/cuprite/cuprite-board/tests/solve.rs"]
scope = ["crates/cuprite/cuprite-board/src/one_shot_solve.rs", "crates/cuprite/cuprite-board/src/conduct.rs", "crates/cuprite/cuprite-board/src/solve.rs", "crates/cuprite/cuprite-board/tests/solve.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4Z499VT0QEGC756GM5NWJ"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "`batt_div` of adc_batt is 1.485 V to 2.121 V without leakage and 1.460 V to 2.146 V with 50 nA; `vbus_div` of esc_a is at most 2.733 V; on 10,000 random resistor groups the ranges equal those of the reference program of U-Q1 as fractions; a group with more than 10 resistors gives the hull of its sources and says so."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.5 E5; 7.10.

Red test: cuprite-board::solve::batt_div_of_adc_batt_is_1485_to_2121_mv.

Rulings: U-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Voltages and currents of a resistor group are monotone in each resistor, source and leakage: the ends of the ranges are enough (2^n exact solves). No floating point. The loop of one_shot_solve.rs becomes a use of this solver.
