+++
id = "01MAP52B3DEESXGRKWX02Y199R"
title = "SPI moves bits to the part whose chip select is low, in the mode that the part states"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:28:50Z"
updated = "2026-12-25T08:45:47Z"
idempotency_key = "plan-1-0-V-037"
aliases = ["plan V-037"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/spi.rs", "creates:crates/quartzite/quartzite-world/tests/spi.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/spi.rs", "crates/quartzite/quartzite-world/tests/spi.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP52902PDVMASDG0YMVB7FG"

[[links]]
kind = "blocked-by"
target = "01MAP5WTEX4GHN5J5522M9CAZ5"

[[links]]
kind = "blocked-by"
target = "01MAP5WVE97WVXGF5GHYV9YHZT"

[[acceptance]]
text = "The IMU of quad_fc gives its identity 0x6A at 8 MHz in its own mode; in a wrong clock mode the read gives shifted bits. With two chip selects low at once the test ends with both parts named; BSY and the FIFO levels follow the shift clock."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.3.

Red test: quartzite-world::spi::a_wrong_clock_mode_shifts_the_bits.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A chip select that rises before the last bit is out is the classic bug: BSY has to fall only after that bit. 8-bit and 16-bit access to the data register push one or two bytes into the FIFO.
