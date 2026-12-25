+++
id = "01MAP547JHFCQYZ9AVNFQKTJN6"
title = "The parts of an Arduino Uno around its processor have part files"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:52Z"
updated = "2026-12-25T08:29:52Z"
idempotency_key = "plan-1-0-U-231"
aliases = ["plan U-231"]
labels = ["1.0", "area-u", "creates:examples/uno_button/pkgs/lib.uno/facets.cupp", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/uno_button/pkgs/lib.uno/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP544XHREFAW2YJZ8TSCR9X"

[[acceptance]]
text = "The 16 MHz resonator, the LED of pin 13 with its amplifier, the reset button and the headers of the Uno R3 have part files with sources, as the published schematic names them; the USB processor and the power switch are one port that gives 5 V and two serial lines."
bound = false
+++

Part of: Arduino Uno, coil winder and Raspberry Pi Pico are boards that cup has checked.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_uno_parts_have_a_maker_and_a_page.

The Uno switches between USB and its regulator with a P-channel FET, which 1.0 cannot state as two sources (U-Q8): start the board at the 5 V supply behind it and write that in the README.
