+++
id = "01MAP5X4WFPWEJZQS04PGVV8J4"
title = "A serial flash is erased, written and read, and the task waits by the tick while the chip works"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:28Z"
updated = "2026-12-25T08:43:28Z"
idempotency_key = "plan-1-0-H-180"
aliases = ["plan H-180"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-mid/src/nor.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/spi.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/qz/tests/spi.rs", "crates/quartzite/quartzite-mid/src/nor.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP52MB1ZNJ30PP90FXDECS5"

[[links]]
kind = "blocked-by"
target = "01MAP5WVE97WVXGF5GHYV9YHZT"

[[acceptance]]
text = "`log.erase(sector)`, `log.write(at, &bytes)` and `log.read(at, &mut buf)` of a W25Q flash send write enable, command and address and ask the busy bit once for each tick; a write over the end of a page is cut in two; an address behind the end is refused or `error.Range`; a chip that does not answer with its identity is `error.NoDevice`."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 25; 12.4.

Red test: qz::spi::a_write_over_a_page_end_is_two_programs.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Commands 9Fh, 06h, 05h, 02h, 20h, D8h, 03h; sizes and times (erase up to 0.4 s, page 3 ms) from the part file. ~BRDZVBE (D-134) builds the flight log on it. A write into a place that was not erased gives the AND of both: read back and answer `error.Failed`.
