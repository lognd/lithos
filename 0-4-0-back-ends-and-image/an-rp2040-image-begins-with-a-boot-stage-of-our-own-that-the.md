+++
id = "01MAP544A9VF8PYEVXE52RBEY7"
title = "An RP2040 image begins with a boot stage of our own that the chip accepts"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:49Z"
updated = "2026-12-25T08:46:06Z"
idempotency_key = "plan-1-0-B-063"
aliases = ["plan B-063"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/tests/rp2040.rs"]
scope = ["crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/quartzite-link/src/lib.rs", "crates/quartzite/quartzite-rt/src/lib.rs", "crates/quartzite/quartzite-rt/tests/startup.rs", "crates/quartzite/quartzite-link/tests/rp2040.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP5X9CFHQ52QP2G5AYMWCYY"

[[acceptance]]
text = "The first 256 bytes of an image for the RP2040 are code that our back end made from the steps of the part file, with the checksum that the boot ROM asks for; the vector table follows. In the emulator the stage, started at its place in RAM, ends at the reset vector with the right stack pointer."
bound = false
+++

Part of: Functions and images run on the Cortex-M0+ of an RP2040.

Rules: 16.1; 24.2; 29.5.2.

Red test: quartzite-link::rp2040::the_boot_stage_has_the_right_checksum.

Read the boot sequence in the RP2040 data sheet: the ROM copies 256 bytes to RAM and compares a CRC32 over the first 252 (polynomial, start value, bit order). The stage of the Pico SDK is BSD-3 and may not ship here (deny.toml). Slow reading will do.
