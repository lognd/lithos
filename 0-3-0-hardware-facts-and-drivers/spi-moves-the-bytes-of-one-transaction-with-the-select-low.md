+++
id = "01MAP5WVE97WVXGF5GHYV9YHZT"
title = "SPI moves the bytes of one transaction with the select low from the first clock to the last"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:19Z"
updated = "2026-12-25T08:43:19Z"
idempotency_key = "plan-1-0-H-173"
aliases = ["plan H-173"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/spi.rs", "crates/quartzite/quartzite-mid/src/spi.rs", "crates/quartzite/qz/tests/spi.rs", "conformance/quartzite/Q03512_elec_spi_clock_above_max/**", "conformance/quartzite/Q07208_decision_spi_sck_missing/**"]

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
text = "A read of 14 bytes at 8 MHz pulls the select of that part low, sends the address, reads 14 bytes in the mode of the part and lets the select rise after BSY fell; never more than 4 bytes are under way, so a higher task may interrupt at any place; `sck:` above the limit of the part is Q03512, no `sck:` Q07208; both cases run."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.4; 19.1.

Red test: qz::spi::the_select_rises_after_the_last_bit.

Codes: Q03512 Q07208.

Rulings: H-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: CR1, CR2.DS and FRXTH, SR.TXE RXNE FTLVL FRLVL BSY, DR by byte access. The task spins: 15 us count as its own time. A transfer over 64 bytes is cut into pieces, so that a shared bus is free in between.
