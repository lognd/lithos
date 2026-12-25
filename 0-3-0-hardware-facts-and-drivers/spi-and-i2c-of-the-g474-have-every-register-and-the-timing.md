+++
id = "01MAP5WTEX4GHN5J5522M9CAZ5"
title = "SPI and I2C of the G474 have every register, and the timing words of I2C are those of the manual"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:18Z"
updated = "2026-12-25T08:43:18Z"
idempotency_key = "plan-1-0-H-053"
aliases = ["plan H-053"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-front/tests/i2c.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[links]]
kind = "blocked-by"
target = "01MAP5WG9NFPGND2G2XJGP4JN2"

[[acceptance]]
text = "SPI1 to SPI3 and I2C1 to I2C3 have each register that is driven with all fields; `timingr` holds the words of RM0440 for a kernel clock of 16 MHz at 100 kHz, 400 kHz and 1 MHz with the edge times that they assume; a word that the manual does not have is gone from the file."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 16.1b; 12.4.

Red test: quartzite-front::i2c::the_timing_words_are_those_of_the_manual.

RM0440 chapter 39 (tables of timing examples) and the chapter on SPI. The words of the fixture are made up. HSI16 as kernel clock makes the words of the manual valid as they stand, whatever the core clock is.
