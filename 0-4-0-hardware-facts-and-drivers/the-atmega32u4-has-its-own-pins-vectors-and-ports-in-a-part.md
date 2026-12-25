+++
id = "01MAP5X9P9K4F7RCCR3MR5TSC2"
title = "The ATmega32U4 has its own pins, vectors and ports in a part file"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:33Z"
updated = "2026-12-25T08:43:33Z"
idempotency_key = "plan-1-0-H-076"
aliases = ["plan H-076"]
labels = ["1.0", "area-h", "creates:packages/lib.microchip/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.microchip/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[acceptance]]
text = "44 pads with their functions, 43 vectors, 2.5 KB of RAM, timers 0, 1 and 3, INT0 to INT3 and INT6, USART1, 1 KB of EEPROM and the fuse bytes stand in the file with their pages; the blocks are those of the ATmega328P at other addresses; a pin that only the other part has is refused."
bound = false
+++

Part of: The ATmega328P and the ATmega32U4 are described by fact files that the drivers read.

Rules: 16.1b.

Red test: quartzite-front::facts::the_atmega32u4_has_43_vectors.

Data sheet ATmega16U4/32U4. No USART0, no timer 2; timer 4 is of another kind: leave it out and say so. USB has vectors but no driver in 1.0. PC6 is OC3A, PB5 is OC1A, PD0 is INT0, and USART1 takes PD2 and PD3.
