+++
id = "01MAP5XHV7XD87JT40TFPF51KY"
title = "The converter of the ATmega takes the time and the error of its data sheet"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:43:42Z"
updated = "2026-12-25T08:43:42Z"
idempotency_key = "plan-1-0-V-140"
aliases = ["plan V-140"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/avr/adc.rs", "creates:crates/quartzite/quartzite-world/tests/avr_adc.rs"]
scope = ["crates/quartzite/quartzite-world/src/avr/adc.rs", "crates/quartzite/quartzite-world/tests/avr_adc.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP53WTYG5YBS6S49F0EZ61A"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[acceptance]]
text = "A conversion takes 13 clocks of the converter, the first one 25; with the clock of the converter above 200 kHz the test ends with that rule; the band of a reading holds the voltage of the net at both ends of the reference."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 12.1.

For ~TAH7AJM (H-213). The reference of an Uno is its 5 V supply, which a USB port may give as 4.75 V.
