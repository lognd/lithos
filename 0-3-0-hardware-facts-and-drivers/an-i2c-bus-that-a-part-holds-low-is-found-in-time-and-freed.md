+++
id = "01MAP5WWPQAJ5TK8RR7NN0WE00"
title = "An I2C bus that a part holds low is found in time and freed by nine clocks"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:20Z"
updated = "2026-12-25T08:43:20Z"
idempotency_key = "plan-1-0-H-175"
aliases = ["plan H-175"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/i2c_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/i2c.rs", "crates/quartzite/qz/tests/i2c_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WTSREHTRXTH1FPVT98DQ"

[[acceptance]]
text = "With SDA low at the start of a transaction the driver takes the pins from the block, gives up to nine clocks at 100 kHz until SDA is high, makes a stop and starts anew; when SDA stays low the read is `error.Bus` within 1 ms and the program goes on; after a reset of the processor the same is done before the first transaction."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3.

Red test: qz::i2c_run::nine_clocks_free_a_held_line.

Rulings: H-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

A processor that resets in the middle of a read leaves the part with a 0 on SDA: the commonest hang of I2C. PE off, pins as open-drain outputs, clocks, stop, pins back, PE on. H-Q4 asks for the reference with an error at each step.
