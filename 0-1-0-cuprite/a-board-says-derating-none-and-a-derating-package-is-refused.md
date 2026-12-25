+++
id = "01MAP50EEF6NWVBFJ158Y7PPKF"
title = "A board says `derating: none`, and a derating package is refused as a form of a later version"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:48Z"
updated = "2026-12-25T08:27:48Z"
idempotency_key = "plan-1-0-U-016"
aliases = ["plan U-016"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "examples/*/board/*.cup", "conformance/cuprite/C50501*/**", "conformance/cuprite/C50601*/**", "docs/spec/cuprite/7_11_power_budget_by_mode.md"]

[[acceptance]]
text = "`derating: std.policy.derating;` is C10001 at the word and names the version; the ten examples and the fixtures that name it say `none`; the report prints `derating: none` once for each board; the six stub cases about derating factors carry the tier of the later version."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.11; 7.21.

Red test: cuprite-front::board_rows::a_derating_package_is_a_form_of_a_later_version.

Rulings: U-Q21 (docs/spec/quartzite/1.0/RULINGS.md).

All ten examples name this table and it does not exist; the path after `derating:` is read and dropped in board.rs. If U-Q21 is answered with a table, this ticket becomes that table (2 points).
