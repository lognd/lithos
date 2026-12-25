+++
id = "01MAP50X2R4PTY3B9600NG936X"
title = "The netlist carries how long after an edge each current signal can be trusted"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:03Z"
updated = "2026-12-25T08:28:03Z"
idempotency_key = "plan-1-0-U-093"
aliases = ["plan U-093"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/transfer.rs", "crates/cuprite/cuprite-board/src/chain.rs", "crates/cuprite/cuprite-board/tests/chain.rs", "crates/quartzite/quartzite-front/src/board/transfer.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "On esc_a `i_a.t_valid` is at most 2.26 us at gain 20 and has one value for each gain 5, 10, 20 and 40, from slew, settling time and the step that the chain can show; a part file without `t_settle_1pct` leaves an open row; qz prints the value it reads."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.5 H1; 7.19 worked numbers.

Red test: cuprite-board::chain::t_valid_of_esc_a_is_2260_ns_at_gain_20.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Model 1.13 us, doubled by settle_margin_ratio 1.0. The logarithm needs an upper bound as a fraction, as the constants of pull_rise.rs. chain.rs already reports `h1` as not run: take it off.
