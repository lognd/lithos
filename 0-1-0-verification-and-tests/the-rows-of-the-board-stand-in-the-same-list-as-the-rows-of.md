+++
id = "01MAP4ZNN2TS0CWFTS2B5K7YFF"
title = "The rows of the board stand in the same list as the rows of the program"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:23Z"
updated = "2026-12-25T08:27:23Z"
idempotency_key = "plan-1-0-V-069"
aliases = ["plan V-069"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/rows.rs"]
scope = ["crates/cuprite/cup/src/check.rs", "crates/cuprite/cuprite-board/src/rows.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/tests/rows.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZMH31YZN1EEZFKSZF66N"

[[acceptance]]
text = "`cup check` writes its rows beside the netlist in the one format, and `qz build` joins them: the list of hello has the supply, pull and rise-time rows of sensor_board with their numbers. A board row that nothing checked is open and named."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.6; lithos 4.8.

Red test: qz::rows::the_rows_of_the_board_are_in_the_list.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Data runs one way, from board to program, so one join inside qz is enough. The open tickets ~MR0CZKD, ~RM2KXY7, ~KG40E01 and ~AWR9SVE build rounds between processes for the same end: see V-Q3.
