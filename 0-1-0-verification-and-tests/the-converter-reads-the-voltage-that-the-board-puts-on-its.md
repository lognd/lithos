+++
id = "01MAP4ZFQ9FRT2B5NAM47Q0M87"
title = "The converter reads the voltage that the board puts on its pin, with the errors of the part"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:16Z"
updated = "2026-12-25T08:45:39Z"
idempotency_key = "plan-1-0-V-018"
aliases = ["plan V-018"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/adc.rs", "creates:crates/quartzite/quartzite-world/src/chain.rs", "creates:crates/quartzite/quartzite-world/tests/adc.rs", "creates:examples/adc_batt/adc_batt/tests/**"]
scope = ["crates/quartzite/quartzite-world/src/st/adc.rs", "crates/quartzite/quartzite-world/src/chain.rs", "crates/quartzite/quartzite-world/tests/adc.rs", "examples/adc_batt/adc_batt/tests/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP4ZEARBDVWGBGT00ZFYMF3"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[acceptance]]
text = "With `drive board.vbat: 3.7Vdc` the program adc_batt prints a band that holds 3700 mV. In the crate test the band holds the truth with both divider resistors at each end of their tolerance; end flag, overrun and conversion time follow the manual."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 12.2; 28.4.

Red test: quartzite-world::adc::the_printed_band_holds_the_driven_voltage.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Counts come from voltage, reference and rounding plus an error that the harness chooses inside the stated bounds. Regulator start, calibration and ADRDY take their time and the driver waits for each.
