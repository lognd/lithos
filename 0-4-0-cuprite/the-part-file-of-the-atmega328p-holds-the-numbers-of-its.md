+++
id = "01MAP544XHREFAW2YJZ8TSCR9X"
title = "The part file of the ATmega328P holds the numbers of its data sheet"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:49Z"
updated = "2026-12-25T08:29:49Z"
idempotency_key = "plan-1-0-U-194"
aliases = ["plan U-194"]
labels = ["1.0", "area-u", "creates:examples/uno_button/pkgs/lib.microchip/facets.cupp", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/uno_button/pkgs/lib.microchip/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4Z26V1A9TQFPCM7SCTXGR"

[[acceptance]]
text = "28 pads of the DIP and 32 of the TQFP, alternate functions, limits for one pin and for the sum of all, levels as shares of the supply, internal pulls, leakage and supply current at 16 MHz and 5 V, each with table and page; 20 numbers drawn at random agree with a second reading."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_atmega328p_has_28_and_32_pads.

New for the rules: a limit on the sum of all pins (200 mA for the part), which is a `groups` row with `i_max`. The reset pin has its own pull with another range.
