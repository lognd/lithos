+++
id = "01MAP518WVSCPBNF882FW1W0V4"
title = "The bus capacitor charges when the motor brakes, and the chopper holds its voltage"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:15Z"
updated = "2026-12-25T08:28:15Z"
idempotency_key = "plan-1-0-V-027"
aliases = ["plan V-027"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/dc_bus.rs", "creates:crates/quartzite/quartzite-world/tests/dc_bus.rs"]
scope = ["examples/bldc_esc/firmware/tests/**", "crates/quartzite/quartzite-world/src/dc_bus.rs", "crates/quartzite/quartzite-world/tests/dc_bus.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50SVBJW7QWRKS5GZT39DW"

[[links]]
kind = "blocked-by"
target = "01MAP50W811H7X4V8J2WGZ4BZ7"

[[links]]
kind = "blocked-by"
target = "01MAP511P1K4RESH39EBN152P2"

[[acceptance]]
text = "With the rotor braking from full speed the bus passes 31.2 V, `regen` turns the chopper on within 125 us and the voltage stays below the rated voltage of the FETs. With `brake.duty(100%)` taken out the test fails, with time and voltage of the worst instant."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 28; lithos 14.5.4.

Red test: quartzite-world::dc_bus::braking_charges_the_bus.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The power of the averaged bridge gives the bus current; the supply of the board cannot take current back. Conversion, period of `regen` and update of the timer add up before the chopper acts: the band must allow that ripple.
