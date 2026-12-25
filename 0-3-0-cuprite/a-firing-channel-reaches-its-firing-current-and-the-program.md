+++
id = "01MAP531B1NFKRTVS0M4SHR964"
title = "A firing channel reaches its firing current, and the program keeps it closed long enough"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:13Z"
updated = "2026-12-25T08:29:13Z"
idempotency_key = "plan-1-0-U-075"
aliases = ["plan U-075"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/one_shot.rs", "crates/cuprite/cuprite-board/src/one_shot_solve.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "conformance/cuprite/C53816*/**", "examples/apogee_fc/board/apogee_fc.cup", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[acceptance]]
text = "On apogee_fc both channels carry at least 1.6 A when closed, above the 0.8 A that fires for certain; a battery port that gives 0.7 A is refused with note `source_limit`; the netlist carries switches, currents and the 10 ms of `t_fire`, and qz refuses a program that opens the switch after 5 ms; a port without `t_no_fire` is an open row; the four stub cases of C53816 are full."
bound = false
+++

Part of: The buses and sensors of a board fit each other and the program.

Rules: 7.3 CU-B7 rules 2 to 5 (N14-L627).

Red test: conformance/cuprite/C53816_one_shot_unsafe__source_limit.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Rules 1 to 3 run (single_point, no_fire, under_fire). The proof that `fire` closes only while `arm` is closed belongs to the program: the text sends it back to the board, here it stays in qz.
