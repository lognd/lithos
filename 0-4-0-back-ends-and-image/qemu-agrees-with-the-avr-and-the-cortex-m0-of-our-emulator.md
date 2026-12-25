+++
id = "01MAP54FA0VHAHR41N1GG1E3EK"
title = "QEMU agrees with the AVR and the Cortex-M0+ of our emulator"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:30:00Z"
updated = "2026-12-25T08:30:00Z"
idempotency_key = "plan-1-0-B-084"
aliases = ["plan B-084"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/qemu.rs"]
scope = [".github/workflows/ci.yml", "crates/quartzite/quartzite-emu/tests/qemu.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP516AWXEV2DWQZN6SN08YH"

[[links]]
kind = "blocked-by"
target = "01MAP53VH2SYCFB3N5YH6KDTC8"

[[links]]
kind = "blocked-by"
target = "01MAP53VTHP45QNEYXSHXPR4E2"

[[links]]
kind = "blocked-by"
target = "01MAP53YM0PWSEYD7FF76TA0S5"

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[acceptance]]
text = "In CI 2,000 random functions for each of the two cores and 100 programs with interrupts at random places give on `qemu-system-avr` and on a small Cortex-M board of `qemu-system-arm` the results of our emulator."
bound = false
+++

Part of: The emulator has the cores of AVR and of the Cortex-M0+.

Rules: 29.5.1.

Red test: quartzite-emu::qemu::qemu_agrees_on_the_two_small_cores.

Rulings: B-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

QEMU models few peripherals of AVR, but its core is enough: results leave over its serial port. Board names from memory, to be checked with `-machine help`: `uno`, and `microbit`, a Cortex-M0 with the instructions of the M0+.
