+++
id = "01MAP5WKC5KPPCQ46VXEE2C7AS"
title = "A pin of a board may have several uses, and each program takes one of them"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:43:11Z"
updated = "2026-12-25T08:43:11Z"
idempotency_key = "plan-1-0-U-065"
aliases = ["plan U-065"]
labels = ["1.0", "area-u", "creates:crates/quartzite/quartzite-front/tests/board_uses.rs"]
scope = ["crates/cuprite/cuprite-front/src/**", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/tests/board_uses.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[links]]
kind = "blocked-by"
target = "01MAP50DMAN0CQB2M1EW6JVRYK"

[[links]]
kind = "blocked-by"
target = "01MAP5WHH1ZF3BMKH05M4G49PY"

[[acceptance]]
text = "With `u2.pa5 as gpio.out or tim2.ch1` on the Nucleo board cup checks direction, level and driver of the net for each use and prints both; blinky drives the pin as an output and fade as a PWM channel from the same netlist; a pin with one use writes the netlist that it wrote before; a program that uses the pin in both ways is refused with both places."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: 5.1a; 7.2.

Ruling H-Q5: one board file serves the six first programs. The netlist lists the uses in the order of the board. A pin whose uses the program does not take gets its output use with its safe level if it has one, else the mode of `unused`.
