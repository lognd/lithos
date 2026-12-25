+++
id = "01MAP5WKZQEHH2XMM95VQW3Z7M"
title = "The converter of the G474 has a clock, and each step of its start waits its full time"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:11Z"
updated = "2026-12-25T08:43:11Z"
idempotency_key = "plan-1-0-H-151"
aliases = ["plan H-151"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WK2FH4MNH2WQ6GABW7BQ"

[[acceptance]]
text = "Before the first access to ADC1 the start writes the clock mode in the common register; it waits the longest start time of the regulator, calibrates, waits for ADRDY and only then arms; with the clock left off, as today, the calibration of the test never ends and the start enters the panic path with the name of the step."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 5.1a; 12.1.

Red test: qz::pwm_cases::the_converter_clock_is_chosen_before_its_first_step.

A comment in stm32g474.qzf says it: `apply` does not set ADC12SEL, whose reset value is no clock. Use CCR.CKMODE = 3 (hclk/4). NOT VERIFIED on hardware: read RM0440 21.4.3 and 21.4.6 to 21.4.9. `settle(3400)` is 20 us at 170 MHz.
