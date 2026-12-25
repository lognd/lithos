+++
id = "01MAP524Y93M63B028NE55AA11"
title = "The I2C controller of the model moves bytes with the times and flags of the part"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:28:44Z"
updated = "2026-12-25T08:45:45Z"
idempotency_key = "plan-1-0-V-035"
aliases = ["plan V-035"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/i2c.rs", "creates:crates/quartzite/quartzite-world/tests/i2c.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/i2c.rs", "crates/quartzite/quartzite-world/tests/i2c.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP5WTSREHTRXTH1FPVT98DQ"

[[links]]
kind = "blocked-by"
target = "01MAP5WWPQAJ5TK8RR7NN0WE00"

[[acceptance]]
text = "A write and a read of 6 bytes with repeated start at 400 kHz take the time that TIMINGR and the rise times of the board give, within one clock. NACK, lost arbitration and a line held low set the flags of the manual, and a part that stretches SCL delays the next byte."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.3.

Red test: quartzite-world::i2c::a_read_with_repeated_start_takes_the_right_time.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Work on the levels of SDA and SCL, so that a stuck line and the nine clear pulses need no special case. The order of TXIS, TC, TCR and STOPF is what the driver depends on.
