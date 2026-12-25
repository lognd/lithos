+++
id = "01MAP5XDEBQ6DW9ZXGGTDKMTSG"
title = "Pins of an ATmega are set and read with the words of the other processors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:37Z"
updated = "2026-12-25T08:43:37Z"
idempotency_key = "plan-1-0-H-211"
aliases = ["plan H-211"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/avr_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/qz/tests/avr_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[acceptance]]
text = "A blink and a button program build for the Uno: an LED pin gets its level before its direction, a key with the inner pull-up gets its PORT bit while DDR stays 0, `led.set(on)` is one `sbi` or `cbi`, and a read waits the one clock of the input stage; a pull-down on a net is Q03501, because the part has none."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 5.1; 20.0.

Red test: qz::avr_run::an_led_pin_gets_its_level_before_its_direction.

Registers PORTx, DDRx, PINx: all in the range of `sbi` and `cbi` on both parts. The reset cause comes from MCUSR and is kept before it is cleared (~C8T2RRW (C-145)). The boot loader of an Uno may clear MCUSR: the cause is then `Unknown`.
