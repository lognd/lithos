+++
id = "01MAP53WTYG5YBS6S49F0EZ61A"
title = "Ports, pull-ups and pin interrupts of the ATmega behave as the data sheet says"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:41Z"
updated = "2026-12-25T08:46:01Z"
idempotency_key = "plan-1-0-V-055"
aliases = ["plan V-055"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/avr/ports.rs", "creates:crates/quartzite/quartzite-world/tests/avr_ports.rs"]
scope = ["crates/quartzite/quartzite-world/src/avr/ports.rs", "crates/quartzite/quartzite-world/tests/avr_ports.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP53TGQ6501EETS3C286J76"

[[links]]
kind = "blocked-by"
target = "01MAP53VTHP45QNEYXSHXPR4E2"

[[links]]
kind = "blocked-by"
target = "01MAP5X7TP219H3AY8MGF15G1V"

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[acceptance]]
text = "A 1 written to PINB5 toggles the pin, a 1 in PORT with DDR 0 turns the pull-up on, and a read sees the pin one clock later. INT0 and INT1 raise their own vectors on the edge that EICRA names, also from two edges that come close together: one interrupt."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 5.1; 22.2.

Red test: quartzite-world::avr_ports::a_one_written_to_pin_toggles_the_output.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The registers appear twice, as I/O address and as data address with an offset of 0x20; the emulator should give one address space to the models. The pin-change groups are not in 1.0: Uno and winder use INTn (H-Q9).
