+++
id = "01MAP503T2FS70K7PMGEHF80XR"
title = "A limit that the board writes itself is computed or refused, never skipped"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:37Z"
updated = "2026-12-25T08:27:37Z"
idempotency_key = "plan-1-0-U-059"
aliases = ["plan U-059"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/require.rs", "creates:crates/cuprite/cuprite-board/tests/require.rs"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "examples/*/board/*.cup", "crates/cuprite/cuprite-board/src/require.rs", "crates/cuprite/cuprite-board/tests/require.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[acceptance]]
text = "`require budget: v3v3.i_load <= u1.out.i_max over power_mode;` and `require run_draw: j1.i_draw <= 110mA over power_mode.run;` are decided on the battery board and print their numbers (below 80 mA and below 105 mA); with 100 mA the second is refused at the line; a `require` of another shape is refused by name; no example has a skipped one."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.3a Obligation rows; 7.11.

Red test: cuprite-board::require::the_two_current_limits_of_sensor_board_are_decided.

Rulings: U-Q18 (docs/spec/quartzite/1.0/RULINGS.md).

board.rs reads require lines for their names only (ROW_KINDS, CLAIM_WORDS). The lines with yield, never_both, mating, hot_plug, part_temp and progress leave the examples.
