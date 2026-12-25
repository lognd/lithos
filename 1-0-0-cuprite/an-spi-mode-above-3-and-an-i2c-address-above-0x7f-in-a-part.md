+++
id = "01MAP55GGQ1D9C0YWMGCMFD7DX"
title = "An SPI mode above 3 and an I2C address above 0x7F in a part file are refused, with full cases"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:34Z"
updated = "2026-12-25T08:30:34Z"
idempotency_key = "plan-1-0-U-017"
aliases = ["plan U-017"]
labels = ["1.0", "area-u"]
scope = ["conformance/cuprite/C53125*/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "`spi: { mode: 4 }` and `i2c_target: { addr: 0x80 }` are C53125 at the value; both cases have a refusing and an accepting side and run in the corpus test; mode 3 and address 0x7F pass."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3b spi, i2c_target.

Red test: conformance/cuprite/C53125_facet_value_out_of_range.

Codes: C53125.

The check is built (facet.rs, facet_value_out_of_range); only the two cases are stubs. They need a part file of their own beside the board: the corpus test reads only _fixtures/pkgs today.
