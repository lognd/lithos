+++
id = "01MAP4Z6FQP981D508JG67W2EY"
title = "The parts on a supply do not draw more than its source can give"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:07Z"
updated = "2026-12-25T08:27:07Z"
idempotency_key = "plan-1-0-U-053"
aliases = ["plan U-053"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/budget.rs"]
scope = ["conformance/cuprite/C50601*/**", "examples/hello_blink/board/blink_board.cup", "examples/quad_fc/board/quad_fc.cup", "examples/bldc_esc/board/esc_a.cup", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/budget.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4Z499VT0QEGC756GM5NWJ"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "The upper currents of all parts of a supply, the input of a regulator included, are added for each power mode and compared with the source. Three examples are refused as they stand and are repaired here: blink_board (60 mA from 50 mA), quad_fc (150.4 mA from 150 mA), esc_a (61 mA from 30 mA). A pin whose current nobody states is an open row with its name."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.5 E6; 7.11.

Red test: conformance/cuprite/C50601_current_rating.

Codes: C50601.

Rulings: U-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The cases __regulator_cascade, __out_port_load and __project_power_role run too; the phase_limit stubs belong to U-095. esc_a: a 3.3 V regulator of its own; blink_board: a port that gives 100 mA; quad_fc: a larger regulator.
