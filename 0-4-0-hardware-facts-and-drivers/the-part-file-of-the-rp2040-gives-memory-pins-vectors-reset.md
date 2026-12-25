+++
id = "01MAP5X9CFHQ52QP2G5AYMWCYY"
title = "The part file of the RP2040 gives memory, pins, vectors, reset causes and the steps that open its flash"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:33Z"
updated = "2026-12-25T08:43:33Z"
idempotency_key = "plan-1-0-H-092"
aliases = ["plan H-092"]
labels = ["1.0", "area-h", "creates:packages/lib.raspberrypi/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.raspberrypi/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5X8E8ZJV29246D7AGRR95"

[[acceptance]]
text = "264 KB of RAM, the window of the flash, the functions of the 30 user pins, 26 vectors and the six free ones, the reset bit of each block and the reset cause stand in the file with their sections; a sequence sets the serial interface to plain reads; the comparison with RP2040.svd shows no difference without a reason."
bound = false
+++

Part of: The RP2040 is described by fact files that the drivers read.

Rules: 16.1b; 16.2.

Red test: quartzite-front::facts::the_rp2040_has_six_free_interrupts.

RP2040 data sheet chapters 2.2, 2.3, 2.10, 2.19 and 4.10 (SSI); names as in pico-sdk src/rp2040/hardware_regs. ~52RBEY7 (B-063) makes the boot stage from the steps, with read command 03h, which every flash chip knows. Core 1 stays in the boot ROM.
