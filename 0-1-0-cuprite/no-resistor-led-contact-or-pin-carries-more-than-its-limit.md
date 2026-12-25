+++
id = "01MAP4ZCN3ADRMH0ANM13FQV9Z"
title = "No resistor, LED, contact or pin carries more than its limit, and every branch counts in the budget"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:13Z"
updated = "2026-12-25T08:27:13Z"
idempotency_key = "plan-1-0-U-056"
aliases = ["plan U-056"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/budget.rs", "creates:crates/cuprite/cuprite-board/src/solve.rs", "creates:crates/cuprite/cuprite-board/tests/budget.rs"]
scope = ["examples/apogee_fc/board/apogee_fc.cup", "crates/cuprite/cuprite-board/src/budget.rs", "crates/cuprite/cuprite-board/src/solve.rs", "crates/cuprite/cuprite-board/tests/budget.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z670VC56WTJNCEZSQQGG"

[[links]]
kind = "blocked-by"
target = "01MAP4Z6FQP981D508JG67W2EY"

[[acceptance]]
text = "An LED from pa5 to ground without a resistor is refused, because nothing limits its current; with 1 kohm it takes at most 1.65 mA, inside the limits of LED and pin; 0.1 ohm across a 3.3 V supply is refused (accepted today, exit 0); apogee_fc is refused, because an igniter takes up to 4.4 A from a battery port that states 3 A, and its port is corrected here."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.5 E6; 7.11.

Red test: cuprite-board::budget::an_led_without_a_resistor_is_refused.

Rulings: U-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

LED and diode: the range of `models.forward` is a source in series. Power is the product of the upper ends, never the vertices (defect 101). A pin that gives current takes it from its own supply: add it there (defect 13).
