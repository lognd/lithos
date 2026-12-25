+++
id = "01MAP54J2YHSY6FSBPZZ6ANZN2"
title = "On an AVR a fault drives the pins safe, keeps its cause and resets through the watchdog"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53ZS1ZK01ZF76WCW0ZMRP"
reporter = "logandapp"
created = "2026-12-25T08:30:03Z"
updated = "2026-12-25T08:46:14Z"
idempotency_key = "plan-1-0-E-118"
aliases = ["plan E-118"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZN3101X68603SZR4V86B"

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[links]]
kind = "blocked-by"
target = "01MAP53XDJCWCVFRSM2P4MF6JC"

[[links]]
kind = "blocked-by"
target = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP5X7TP219H3AY8MGF15G1V"

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[links]]
kind = "blocked-by"
target = "01MAP5X9P9K4F7RCCR3MR5TSC2"

[[acceptance]]
text = "With interrupts off the panic path of uno_button writes the safe levels into PORTB, PORTC and PORTD as three constants, switches the compare outputs of the timers off, writes the record and starts the watchdog at 16 ms, in this order."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3.

Red test: quartzite-mid::runtime::the_avr_panic_path_drives_the_pins_safe.

Rulings: E-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

An AVR has no reset request and no fault exceptions. With its COM bits 0 a compare pin follows its PORT bit again (data sheet, Compare Match Output Unit), so the level has to stand there first. 16 ms is the shortest time of the watchdog. The judge is ref/panic_path.py.
