+++
id = "01MAP4ZBJ7YNHXRTVRB3029R9P"
title = "`{v:mV}` prints the number, its bound and its unit"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:12Z"
updated = "2026-12-25T08:45:37Z"
idempotency_key = "plan-1-0-N-077"
aliases = ["plan N-077"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-mid/src/body/format.rs", "creates:crates/quartzite/quartzite-mid/tests/format.rs"]
scope = ["examples/adc_batt/adc_batt/adc_batt.qz", "crates/quartzite/quartzite-mid/src/body/format.rs", "crates/quartzite/quartzite-mid/tests/format.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z8HWY4GX6CW53DRE0WXS"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[acceptance]]
text = "adc_batt sends the line `batt 3812 +/- 74 mV`, with the two numbers of the count that the test sets, over the emulated UART; `{n}`, `{x:.2V}` and `{v:mV}` give the text of the reference printer for 10,000 random values, and `{v:mA}` is R25301."
bound = false
+++

Part of: A reading keeps its unit and its bound until the program names one end.

Rules: 7.1; lithos 3.2.

Red test: quartzite-mid::format::text_equals_the_reference_printer.

Rulings: N-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Digits are a constant of the format, so the length of the text is bounded and the queue can be sized. No division by 10 in 64 bits on M0+: use a table of powers.
