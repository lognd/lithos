+++
id = "01M9VVKJ66C04KTJBVD6698J3F"
title = "W2: tim1 and channel takes, gate-net roles, PWM facts, dead-time solve, S4 and panic writes"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01M9VS89NNTMV1SQWRPCZ5VG5N"
reporter = "logandapp"
created = "2026-12-15T03:23:13Z"
updated = "2026-12-15T08:51:47Z"
idempotency_key = "esc-w2-pwm"
scope = ["crates/quartzite/**", "crates/cuprite/**", "conformance/**", "examples/bldc_esc/**", "docs/spec/**", "examples/blinky/**", "frob-baseline.toml"]

[[acceptance]]
text = "Given the shipped bldc_esc, when qz build runs, then it passes the tim1 take and stops at the adc1 take"
bound = true
+++
