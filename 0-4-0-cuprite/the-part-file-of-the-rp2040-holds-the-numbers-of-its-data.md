+++
id = "01MAP541D2CKKFM3NVZKJ1T7T9"
title = "The part file of the RP2040 holds the numbers of its data sheet"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:46Z"
updated = "2026-12-25T08:29:46Z"
idempotency_key = "plan-1-0-U-196"
aliases = ["plan U-196"]
labels = ["1.0", "area-u", "creates:examples/pico_adc/pkgs/lib.raspberrypi/facets.cupp", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/pico_adc/pkgs/lib.raspberrypi/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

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
text = "56 pads and the ground pad, the functions of the 30 user pins, levels and limits of the drive strengths, the limit on the sum of all pins, pulls, leakage, the core supply from its own regulator and the ADC with its capacitor, each with table and page; 20 numbers drawn at random agree with a second reading."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_rp2040_has_56_pads.

Every user pin starts with its pull-down on: that is its reset state. The level at a given current depends on the drive strength: state it for the reset value.
