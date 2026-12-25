+++
id = "01MAP5XGFNBKN6K0RSQTAH7AJM"
title = "Converter and PWM of an ATmega are claimed with the words of the G474"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5XENDPDNAXQM0GCQNY1RN"
reporter = "logandapp"
created = "2026-12-25T08:43:40Z"
updated = "2026-12-25T08:43:40Z"
idempotency_key = "plan-1-0-H-213"
aliases = ["plan H-213"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/avr_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/quartzite-mid/src/pwm.rs", "crates/quartzite/qz/tests/avr_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[links]]
kind = "blocked-by"
target = "01MAP5XDEBQ6DW9ZXGGTDKMTSG"

[[acceptance]]
text = "`board.adc.claim(min_sample_time: 10us)` converts on `read()` in 104 us at 125 kHz, the first time in 200 us, against AVcc; `board.tim1.claim(at: 1kHz +/- 1%, count: .edge)` with `ch(1).pwm(out: board.d9)` gives duties of 0, 50 and 100 percent without a spike at either end."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 5.1a; 12.1.

Red test: qz::avr_run::a_read_takes_thirteen_converter_clocks.

Rulings: H-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

Registers ADMUX, ADCSRA, DIDR0, ADCL before ADCH; TCCR1A, TCCR1B, ICR1, OCR1A. No reference program needs them: they are what each owner of an Arduino tries next (analogRead, analogWrite). ~DAP0HYA (V-056) and ~YJAZGQG (V-057) model both.
