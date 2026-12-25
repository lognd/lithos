+++
id = "01MAP5X84H30Y3DY8QRK5HVD7T"
title = "Ports, pin interrupts and timers of the ATmega are block files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:32Z"
updated = "2026-12-25T08:43:32Z"
idempotency_key = "plan-1-0-H-074"
aliases = ["plan H-074"]
labels = ["1.0", "area-h", "creates:packages/lib.microchip/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.microchip/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WT4P7ZB3QDPFNHJSJTPE"

[[links]]
kind = "blocked-by"
target = "01MAP5X7TP219H3AY8MGF15G1V"

[[acceptance]]
text = "PORTx, DDRx and PINx, EICRA, EICRB, EIMSK and EIFR, and timers 0, 1 and 3 with their prescaler list, compare mode and fast PWM have every register with address, width, access, reset value and page; timer 0 at 1 kHz is prescaler 64 with the compare value 249."
bound = false
+++

Part of: The ATmega328P and the ATmega32U4 are described by fact files that the drivers read.

Rules: 16.1b.

Red test: quartzite-front::facts::timer0_has_its_list_of_prescalers.

16-bit registers go through one TEMP byte: high byte first on a write, low byte first on a read. A 1 written to PINx toggles the pin. Timers 0, 1 and 3 share one prescaler. For ~C702GAN (C-143), ~GV8PVHS (B-054) and ~DAP0HYA (V-056).
