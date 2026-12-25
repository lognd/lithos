+++
id = "01MAP4ZP6EYZWXHQ2MQYZVHDJD"
title = "An ADC input behind a high resistance has time enough or a capacitor large enough"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:23Z"
updated = "2026-12-25T08:45:40Z"
idempotency_key = "plan-1-0-U-074"
aliases = ["plan U-074"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/adc_source.rs"]
scope = ["conformance/cuprite/C53708*/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "examples/adc_batt/adc_batt/**", "crates/quartzite/quartzite-front/src/board/transfer.rs", "crates/cuprite/cuprite-board/src/adc_source.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z670VC56WTJNCEZSQQGG"

[[links]]
kind = "blocked-by"
target = "01MAP5WKNYN6P3C5W93VEP40FG"

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[acceptance]]
text = "adc_batt passes with its 100 nF (80 nF against the 41 nF that 12 bits and 5 pF need) when it converts at most once in 20.7 ms, and is C53708 as written, because it converts without pause; without the capacitor 500 kohm needs 25.3 us of sample time and 0.5 us is refused; both cases of C53708 run."
bound = false
+++

Part of: The buses and sensors of a board fit each other and the program.

Rules: 7.5 H4.

Red test: conformance/cuprite/C53708_adc_source_impedance.

Codes: C53708.

Rulings: U-Q13 (docs/spec/quartzite/1.0/RULINGS.md).

cup writes source resistance, capacitor and c_sh of each analog net; the comparison runs in qz, which knows the times. adc_batt.qz takes the ADC `continuous`: change the program in this ticket.
