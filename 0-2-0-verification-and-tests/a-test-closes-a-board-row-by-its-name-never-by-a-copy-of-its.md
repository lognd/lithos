+++
id = "01MAP519ETCHTAFFWXND1H019T"
title = "A test closes a board row by its name, never by a copy of its text"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:16Z"
updated = "2026-12-25T08:28:16Z"
idempotency_key = "plan-1-0-V-080"
aliases = ["plan V-080"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/esc_tests.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/quartzite-front/src/testnames.rs", "crates/quartzite/qz/src/runner.rs", "examples/bldc_esc/firmware/tests/**", "crates/quartzite/qz/tests/esc_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNN2TS0CWFTS2B5K7YFF"

[[links]]
kind = "blocked-by"
target = "01MAP514BVD5ZQ72MRM63TWTH7"

[[links]]
kind = "blocked-by"
target = "01MAP51620WE9B0M4MM7B0XEYA"

[[acceptance]]
text = "`expect clamp: holds(board.vbus_clamp)` judges the sentence of the board on the model, and the row becomes `tested`. `holds(board.no_such_row)` is R20201 with the nearest name, and a row whose `when` never came true in the run stays open."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4; 28.4.

Red test: qz::esc_tests::a_test_closes_the_row_vbus_clamp.

Rulings: V-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

The code that judges the sentence and the code that prints it are one. phase_limit reads the largest of the three phase currents of the model; its bound comes from the row, the test file holds no number.
