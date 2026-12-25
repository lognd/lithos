+++
id = "01MAP502442TGRJTHFQTJ6A4HB"
title = "A pin that the program drives and whose net names no safe level is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:35Z"
updated = "2026-12-25T08:27:35Z"
idempotency_key = "plan-1-0-E-112"
aliases = ["plan E-112"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/tests/board.rs", "conformance/quartzite/Q07103*/**", "examples/*/board/*.cup"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[acceptance]]
text = "hello_blink without `safe(off: low)` on its LED net is Q07103 at the run argument, with the clause for the board file as the edit; so is a PWM claim of such a net; the ten examples build, and the case is full."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3; 5.1.

Red test: conformance/quartzite/Q07103_fact_pin_safe_missing.

Codes: Q07103.

Today cup and qz end with exit 0 and the panic path writes nothing. The nets esc1 to esc4, servo_pwm, servo_sig, step_pulse and the pwm_ nets of esc_a have no level: give their boards one. The waiver of 27.5 stays.
