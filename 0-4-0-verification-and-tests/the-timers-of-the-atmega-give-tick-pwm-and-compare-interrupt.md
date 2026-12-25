+++
id = "01MAP53Y14MP75VN4REDAP0HYA"
title = "The timers of the ATmega give tick, PWM and compare interrupt at the right cycle"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:42Z"
updated = "2026-12-25T08:46:02Z"
idempotency_key = "plan-1-0-V-056"
aliases = ["plan V-056"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/avr/timers.rs", "creates:crates/quartzite/quartzite-world/tests/avr_timers.rs"]
scope = ["crates/quartzite/quartzite-world/src/avr/timers.rs", "crates/quartzite/quartzite-world/tests/avr_timers.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB0GBTCEX1P0ES62HJEF"

[[links]]
kind = "blocked-by"
target = "01MAP53WTYG5YBS6S49F0EZ61A"

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[acceptance]]
text = "Timer 1 in CTC mode with prescaler 64 and OCR1A 249 raises its line every 16000 cycles. Fast and phase-correct PWM give the duties of the data sheet at 0 and at the top value; a compare value written below the counter is missed until the wrap, as on the part."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 20.4.

Red test: quartzite-world::avr_timers::the_tick_comes_every_16000_cycles.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The prescaler is shared by timers 0 and 1 and runs freely, so the first period is short. 16-bit registers go through one TEMP byte: a handler between the two halves breaks the value, and the model has to show that.
