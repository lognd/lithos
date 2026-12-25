+++
id = "01MAP4ZAEXPKBKXQE2P690CFGY"
title = "Air temperature, port ranges and trace capacitance of a board reach the rules as numbers"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:11Z"
updated = "2026-12-25T08:27:11Z"
idempotency_key = "plan-1-0-U-015"
aliases = ["plan U-015"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/facts.rs", "creates:crates/cuprite/cuprite-board/tests/facts.rs"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/tests/board_rows.rs", "crates/cuprite/cuprite-board/src/facts.rs", "crates/cuprite/cuprite-board/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z0TA1Z1SV94VQ56HYW44"

[[acceptance]]
text = "A rule can ask the compiled sensor_board for its air temperature (-20..=60 degC), for `v_oc`, `i` and `z_src` of port j1, and for the summed trace capacitance of net sda1 (15..=40 pF); a port field that is no range is refused at the field; `boundary` is no longer a skipped name."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.2 ports; 7.3 Objects.

Red test: cuprite-board::facts::the_board_numbers_of_sensor_board_are_read.

board.rs skips `boundary` as a group today. R5-9 makes two `parasitic` lines of one net add up: take the sum from there.
