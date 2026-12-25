+++
id = "01MAP53V7HKNJTTJ4Y5S802BWZ"
title = "The part file of the ATmega32U4 holds the numbers of its data sheet"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:39Z"
updated = "2026-12-25T08:29:39Z"
idempotency_key = "plan-1-0-U-195"
aliases = ["plan U-195"]
labels = ["1.0", "area-u", "creates:examples/winder/pkgs/lib.microchip/facets.cupp", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/winder/pkgs/lib.microchip/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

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
text = "44 pads, alternate functions, limits for one pin and for each group of pins, levels, pulls, leakage, the USB supply with its own regulator and supply current at 16 MHz and 5 V, each with table and page; 20 numbers drawn at random agree with a second reading."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_atmega32u4_has_44_pads.

The pins ucap and uvcc make a small 3.3 V supply: a `power_out` with a required capacitor. The boot loader pin (hwb, pe2) needs a level at reset.
