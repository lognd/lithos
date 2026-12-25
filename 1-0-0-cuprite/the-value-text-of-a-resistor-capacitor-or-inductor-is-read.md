+++
id = "01MAP54SSN3K68T15RZN1VKMEZ"
title = "The value text of a resistor, capacitor or inductor is read as people write it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:11Z"
updated = "2026-12-25T08:30:11Z"
idempotency_key = "plan-1-0-U-173"
aliases = ["plan U-173"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/value_text.rs", "creates:crates/cuprite/cuprite-interchange/tests/value_text.rs"]
scope = ["crates/cuprite/cuprite-interchange/src/value_text.rs", "crates/cuprite/cuprite-interchange/tests/value_text.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z0TA1Z1SV94VQ56HYW44"

[[links]]
kind = "blocked-by"
target = "01MAP54PC3VFZ8713W99YVS6DC"

[[acceptance]]
text = "`10k`, `4k7`, `2R2`, `0R`, `100n`, `0.1uF`, `4u7 16V` and `10k 1%` read to the right range; without a tolerance the stated default is taken (5 percent for R, 20 percent for C and L) and listed as an assumption; any other text is an open row with the reference, never zero."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.20.

Red test: cuprite-interchange::value_text::common_value_texts_read_right.

Rulings: U-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

`100m` is ambiguous on a capacitor and legal on a shunt: decide by the letter of the reference. `M` is mega and `m` is milli, always. The micro sign has two code points: read both.
