+++
id = "01MAP5WTSREHTRXTH1FPVT98DQ"
title = "An I2C transaction runs on interrupts, ends in a stated time and says what went wrong"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:18Z"
updated = "2026-12-25T08:43:18Z"
idempotency_key = "plan-1-0-H-174"
aliases = ["plan H-174"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/i2c_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/i2c.rs", "crates/quartzite/quartzite-mid/src/i2c.rs", "conformance/quartzite/Q03516*/**", "crates/quartzite/qz/tests/i2c_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP53QDFJ7PXDP4H1ZGMP01K"

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WF1BF1EYZC2P8SPC12QV"

[[links]]
kind = "blocked-by"
target = "01MAP5WHH1ZF3BMKH05M4G49PY"

[[links]]
kind = "blocked-by"
target = "01MAP5WTEX4GHN5J5522M9CAZ5"

[[acceptance]]
text = "A read of 6 bytes from a register is start, address, register, repeated start, address, 6 bytes, stop, about 0.21 ms at 400 kHz; a missing acknowledge is `error.Nack`, a limit that passes `error.Timeout`, and after each the next transaction works; a part that is slower than the bus is Q03516 at the claim; the case runs."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3; 12.4.

Red test: qz::i2c_run::a_register_read_is_the_sequence_of_the_manual.

Codes: Q03516.

Rulings: H-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: CR2, ISR (TXIS TC RXNE NACKF STOPF BERR ARLO), ICR, TXDR, RXDR. Longest time: bits at the slowest SCL plus the stretch that the part states. ~63MJWG3 (C-049) puts the ceiling around it. One behaviour with two handlers, so 5 points.
