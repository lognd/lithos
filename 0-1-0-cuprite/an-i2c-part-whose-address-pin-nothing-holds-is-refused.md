+++
id = "01MAP50EQ75P3VSM9Q2BBNGQ00"
title = "An I2C part whose address pin nothing holds is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:48Z"
updated = "2026-12-25T08:27:48Z"
idempotency_key = "plan-1-0-U-071"
aliases = ["plan U-071"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/i2c_addr.rs", "conformance/cuprite/C53102*/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "An address pin listed as `nc` and an address pin that an output drives are C53102 at the part, with the pin; a pin on a strap net, a supply or a ground passes; both cases run."
bound = false
+++

Part of: The buses and sensors of a board fit each other and the program.

Rules: 7.6 I2c; 7.5 E10.

Red test: conformance/cuprite/C53102_addr_unstrapped.

Codes: C53102.

i2c_addr.rs already finds the held level and leaves an unheld pin as an open row: turn that row into the refusal.
