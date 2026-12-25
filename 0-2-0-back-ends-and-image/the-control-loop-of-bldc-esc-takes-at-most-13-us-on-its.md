+++
id = "01MAP50Z6B3NZQBPSJJ0EGNPV7"
title = "The control loop of bldc_esc takes at most 13 us on its longest path, and CI holds the number"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:05Z"
updated = "2026-12-25T08:28:05Z"
idempotency_key = "plan-1-0-B-037"
aliases = ["plan B-037"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs"]
scope = ["crates/quartzite/qz/tests/examples.rs", "crates/quartzite/quartzite-native/src/select.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDRT3NP6K7EHBC21BZGM"

[[links]]
kind = "blocked-by"
target = "01MAP50QFCWNEH9EK1951KR86F"

[[links]]
kind = "blocked-by"
target = "01MAP50T4MFY4BKPJNMJGR1F54"

[[links]]
kind = "blocked-by"
target = "01MAP50XBWVGJ21XJFCS35APRW"

[[acceptance]]
text = "The longest path through `current` and the functions it calls has at most 1,500 instructions and 2,200 cycles in the table of the part, 13 us at 170 MHz; today it has 4,193 instructions and 25 to 40 us. A test holds the numbers of bldc_esc and quad_fc, and they may only fall."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 21.3; 28.

Red test: qz::examples::the_motor_loop_stays_under_2200_cycles.

Counted from the low-level text with values in registers: 870 instructions, 1,120 cycles. If more is left: an address computed twice, a rest beside its quotient, known constants. A loaded value is used again only up to the next event (B-Q1).
