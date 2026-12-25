+++
id = "01MAP5456Q2AQ4X03CW191J2DX"
title = "The parts of a Raspberry Pi Pico around its processor have part files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:50Z"
updated = "2026-12-25T08:29:50Z"
idempotency_key = "plan-1-0-U-235"
aliases = ["plan U-235"]
labels = ["1.0", "area-u", "creates:examples/pico_adc/pkgs/lib.pico/facets.cupp", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/pico_adc/pkgs/lib.pico/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP541D2CKKFM3NVZKJ1T7T9"

[[acceptance]]
text = "Flash, 12 MHz crystal, buck-boost regulator, supply diode, LED, button and headers of the Pico have part files with sources, as the published design files name them; the regulator states its range and largest current at the voltages of USB."
bound = false
+++

Part of: Arduino Uno, coil winder and Raspberry Pi Pico are boards that cup has checked.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_pico_parts_have_a_maker_and_a_page.

USB feeds the board through one diode and a second supply may be joined behind it, so `from [d1.k]` with a list is the right form (~2HPZSSQ (U-052)). The enable pin of the regulator has a pull-up and stands on a header pin.
