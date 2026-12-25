+++
id = "01MAP5061N62MM8R4BH8QDNAD2"
title = "A part whose numbers do not hold over the air temperature of the board is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:39Z"
updated = "2026-12-25T08:27:39Z"
idempotency_key = "plan-1-0-U-021"
aliases = ["plan U-021"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/facts.rs", "creates:crates/cuprite/cuprite-board/tests/facts.rs"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "examples/*/pkgs/*/facets.cupp", "crates/cuprite/cuprite-board/src/facts.rs", "crates/cuprite/cuprite-board/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZAEXPKBKXQE2P690CFGY"

[[acceptance]]
text = "A part file states `t_range: -40degC..=85degC`; on a board with air up to 100 degC the part line is refused with both ranges (R25901); a part file without `t_range` leaves one open row that names the part; the report says once that heat made by the parts is not claimed."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3 Thermal assumption; 7.4.

Red test: cuprite-board::facts::a_part_stated_to_85_degc_is_refused_on_a_100_degc_board.

Rulings: U-Q20 (docs/spec/quartzite/1.0/RULINGS.md).

Defect 20: a part without a temperature row is read at air temperature although a regulator runs 51 K hotter. This rule claims less and is true.
