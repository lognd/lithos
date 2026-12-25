+++
id = "01MAP54B95KYN1JY160Z20G43G"
title = "uno_button has a board: an Arduino Uno R3 with a button on pin 2"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:56Z"
updated = "2026-12-25T08:29:56Z"
idempotency_key = "plan-1-0-U-232"
aliases = ["plan U-232"]
labels = ["1.0", "area-u", "creates:examples/uno_button/board/uno_r3.cup", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/uno_button/board/uno_r3.cup", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6FQP981D508JG67W2EY"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCCG3R0JK09Y1BQSAKGB"

[[links]]
kind = "blocked-by"
target = "01MAP52FWESNJY128SCY4YAXT1"

[[links]]
kind = "blocked-by"
target = "01MAP547JHFCQYZ9AVNFQKTJN6"

[[acceptance]]
text = "uno_r3.cup checks with no open row: ATmega328P on 5 V and 16 MHz, the LED on pb5, a button from pd2 to ground held by the internal pull; the program `uno_button` builds against its netlist; a second LED without a resistor is refused."
bound = false
+++

Part of: Arduino Uno, coil winder and Raspberry Pi Pico are boards that cup has checked.

Rules: 1.0/00_scope.md 3.

Red test: cup::examples::the_uno_board_has_no_open_row.

Name the nets as the headers of the board do (`d2`, `d13`), so that a reader finds the pin in their hand. `lithos new` can copy this file.
