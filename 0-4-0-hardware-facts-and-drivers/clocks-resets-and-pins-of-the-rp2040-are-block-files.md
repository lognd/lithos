+++
id = "01MAP5XA07TNTC0803RB3S12C9"
title = "Clocks, resets and pins of the RP2040 are block files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:34Z"
updated = "2026-12-25T08:43:34Z"
idempotency_key = "plan-1-0-H-094"
aliases = ["plan H-094"]
labels = ["1.0", "area-h", "creates:packages/lib.raspberrypi/**"]
scope = ["crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-mid/src/rt/mmio.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.raspberrypi/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WT4P7ZB3QDPFNHJSJTPE"

[[links]]
kind = "blocked-by"
target = "01MAP5X9CFHQ52QP2G5AYMWCYY"

[[acceptance]]
text = "XOSC, both PLLs, CLOCKS, RESETS, IO_BANK0, PADS_BANK0 and SIO have every register that is driven; the file states the three alias addresses for toggle, set and clear, and a field write uses one store to them; the row for 125 MHz from a crystal of 12 MHz names each divider and the lock times."
bound = false
+++

Part of: The RP2040 is described by fact files that the drivers read.

Rules: 16.1b.

Red test: quartzite-front::facts::a_field_write_on_the_rp2040_is_one_store.

Data sheet chapters 2.1.2 (atomic access), 2.3.1, 2.14 to 2.19. A block reads as zero while its reset bit is set: RESET_DONE is awaited after each release. SIO has set and clear registers of its own and no aliases.
