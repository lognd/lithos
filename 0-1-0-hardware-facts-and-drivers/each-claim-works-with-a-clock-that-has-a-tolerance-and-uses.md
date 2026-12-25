+++
id = "01MAP5WFZ2F6KD06ZWNNTG934S"
title = "Each claim works with a clock that has a tolerance, and uses the end that is worse for it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:07Z"
updated = "2026-12-25T08:43:07Z"
idempotency_key = "plan-1-0-H-105"
aliases = ["plan H-105"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/items/i2c.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/ratio.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "examples/bldc_esc/**", "examples/apogee_fc/**", "examples/quad_fc/**"]

[[acceptance]]
text = "With 170 MHz +/- 1 percent the tick keeps its divider and the report prints 0.99 to 1.01 ms; `at: 1kHz +/- 1%` is accepted and `+/- 0.5%` refused with the tolerance of the clock as the reason; a baud rate adds divisor error and tolerance against its limit of 2 percent; a least wait counts at the fast end."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 5.1a; 12.x; 20.4.

Red test: quartzite-mid::runtime::a_tick_from_a_clock_with_a_band_prints_its_band.

Rulings: H-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

`tick_start` (rt/units.rs) and items/i2c.rs refuse a clock with a band; spi.rs takes its fast end already. bldc_esc, apogee_fc and quad_fc ask for 0.5 percent and run from the inner oscillator: write 1.5. ~T4XJR5W (C-087) reads the short end of a period.
