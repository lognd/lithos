+++
id = "01MAP50E5SSKS7PJF6H3367N13"
title = "A bare number given to a pin or to `duty` is refused with the word to write"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:48Z"
updated = "2026-12-25T08:27:48Z"
idempotency_key = "plan-1-0-N-005"
aliases = ["plan N-005"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/duty.rs", "conformance/lithos/R25218_bare_int_to_port/**"]

[[acceptance]]
text = "`led.set(1)` is R25218 at the `1` and offers `true`, `l.duty(50)` and `l.duty(0.5)` are R25218 and offer `50%`; the case is full on both sides."
bound = false
+++

Part of: The first programs can write the numbers of their first page.

Rules: 5.1; 5.1a.

Red test: conformance/lithos/R25218_bare_int_to_port.

Codes: R25218.

Today the three give R25301, exit 3 and R25313 `unit_unknown`. This is the habit of `digitalWrite(13, 1)` and `analogWrite(9, 128)`.
