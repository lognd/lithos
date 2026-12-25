+++
id = "01MAP5WX0JQQ6N2809REQHW4AA"
title = "A sensor that takes a command and answers later with a check byte is read like any other"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:20Z"
updated = "2026-12-25T08:43:20Z"
idempotency_key = "plan-1-0-H-178"
aliases = ["plan H-178"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/facts/part.rs", "creates:crates/quartzite/quartzite-mid/src/part.rs", "creates:crates/quartzite/qz/tests/i2c_run.rs"]
scope = ["examples/grow_node/pkgs/lib.grow/**", "crates/quartzite/quartzite-front/src/facts/part.rs", "crates/quartzite/quartzite-mid/src/part.rs", "crates/quartzite/qz/tests/i2c_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WTSREHTRXTH1FPVT98DQ"

[[links]]
kind = "blocked-by"
target = "01MAP5WWCWDCG6B86S70MDPQHF"

[[acceptance]]
text = "The air sensor of grow_node (an SHT4x at 0x44) gets its command, is left alone for the time of its file and gives 6 bytes with two check bytes; `air.read()` waits for its own measurement and gives temperature and humidity; a wrong check byte is `error.Checksum`; the wait of 9 ms holds neither the bus nor the processor."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3.

Red test: qz::i2c_run::a_wrong_check_byte_is_an_error.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The same record as ~TGEEW8B (H-171) with `command 0xFD` and `after 9ms` in place of a register, and `crc8(poly: 0x31, init: 0xFF)` over each two bytes. Data sheet of the SHT4x: times, maps, accuracy. The part does not acknowledge while it measures. For ~YG949MG (D-142).
