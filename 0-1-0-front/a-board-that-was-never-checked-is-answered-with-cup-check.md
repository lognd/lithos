+++
id = "01MAP50C7XS8H0K6X0FX8QQJT3"
title = "A board that was never checked is answered with `cup check`, not with version control"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:46Z"
updated = "2026-12-25T08:27:46Z"
idempotency_key = "plan-1-0-F-058"
aliases = ["plan F-058"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/qz/src/workspace.rs", "crates/quartzite/qz/tests/workspace.rs"]

[[acceptance]]
text = "With `.lithos/run` deleted `qz check` says that the board has not been checked and `= fix: cup check`. `sensor_bord@b` is answered with `sensor_board@b`, and `sensor_board@c` with the revision the workspace has."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1 (a product binary run by hand).

Red test: qz::workspace::a_board_never_checked_is_answered_with_cup_check.

The code R26003 stays with area V; only its text and fix change. The boards of the workspace are the `.cup` files of its members. This is the first message a beginner meets after a clone.
