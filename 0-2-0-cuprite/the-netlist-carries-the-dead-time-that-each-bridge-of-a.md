+++
id = "01MAP50WSSV3P95Q6SSJ5FZ9JN"
title = "The netlist carries the dead time that each bridge of a board needs"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:03Z"
updated = "2026-12-25T08:28:03Z"
idempotency_key = "plan-1-0-U-091"
aliases = ["plan U-091"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/dead_time.rs", "creates:crates/cuprite/cuprite-board/tests/dead_time.rs"]
scope = ["conformance/cuprite/C53726*/**", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "examples/bldc_esc/pkgs/lib.example/facets.cupp", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/dead_time.rs", "crates/cuprite/cuprite-board/tests/dead_time.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "On esc_a `bridge_a.dead_time_min` is 91 ns: 62 nC / 2 A = 31 ns, 40 ns of the driver, 20 ns of margin, each part listed; brake_a gets its own once the file of its driver states a gate current; a FET with neither switching times nor a gate charge is C53726 at the instance; the gate current is the one that the board states for the driver, else the reset value of the part file."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.3 Bridges and the dead-time row; 7.5 H9.

Red test: conformance/cuprite/C53726_switching_band_missing.

Codes: C53726.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The driver's own dead time counts as zero (H9). `require dead_time: margin >= 20ns` is read and dropped today (board.rs:1596). The stub __qg_vgs_exceeded becomes full; the three about typical values and gate resistors leave 1.0.
