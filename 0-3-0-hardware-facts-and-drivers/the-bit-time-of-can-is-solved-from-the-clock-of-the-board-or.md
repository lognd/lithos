+++
id = "01MAP5X1CAP0F8P2SJ2TVY91CB"
title = "The bit time of CAN is solved from the clock of the board, or refused with the tolerance it needs"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:25Z"
updated = "2026-12-25T08:43:25Z"
idempotency_key = "plan-1-0-H-191"
aliases = ["plan H-191"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/items/can.rs", "creates:crates/quartzite/quartzite-front/tests/can.rs"]
scope = ["conformance/quartzite/Q06106*/**", "crates/quartzite/quartzite-front/src/items/can.rs", "crates/quartzite/quartzite-front/tests/can.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WYV8PZV7SQWW1K7PM7GZ"

[[links]]
kind = "blocked-by"
target = "01MAP5WZ5AGA53K9QV9N5ZZDGG"

[[acceptance]]
text = "With a crystal of 8 MHz `bitrate: 500kbaud, sample_point: 75%..=87.5%` gives 16 quanta, 12 of them before the sample, and a jump width of 4, which allows a clock error of 0.98 percent; the same claim on HSI16 with 1 percent is Q06106 with both numbers; a rate that no divider meets is Q06106 with the nearest; the case runs."
bound = false
+++

Part of: CAN frames and blocks of memory move by drivers with stated limits.

Rules: 12.x.

Red test: conformance/quartzite/Q06106_can_bit_timing_unreachable.

Codes: Q06106.

Rulings: H-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

ISO 11898-1: df <= min(PS1, PS2) / (2 * (13 * n - PS2)) and df <= SJW / (20 * n), n quanta in a bit. Of the settings in the asked range take the one that allows the largest error. Exact fractions, and a test against the list of all settings.
