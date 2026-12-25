+++
id = "01MAP547VYNMNGDJ4A936N5Y9E"
title = "pico_adc has a board: a Raspberry Pi Pico with three analog inputs"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:52Z"
updated = "2026-12-25T08:29:52Z"
idempotency_key = "plan-1-0-U-236"
aliases = ["plan U-236"]
labels = ["1.0", "area-u", "creates:examples/pico_adc/board/pico_adc.cup", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/pico_adc/board/pico_adc.cup", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6FQP981D508JG67W2EY"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCCG3R0JK09Y1BQSAKGB"

[[links]]
kind = "blocked-by"
target = "01MAP4ZP6EYZWXHQ2MQYZVHDJD"

[[links]]
kind = "blocked-by"
target = "01MAP52FWESNJY128SCY4YAXT1"

[[links]]
kind = "blocked-by"
target = "01MAP5456Q2AQ4X03CW191J2DX"

[[acceptance]]
text = "pico_adc.cup checks with no open row: RP2040 at 3.3 V, the LED on gpio25, a divider on each of gpio26 to gpio28 whose resistance fits the sample time, the filtered reference; a 5 V signal on an analog pin is refused; the program `pico_adc` builds against its netlist."
bound = false
+++

Part of: Arduino Uno, coil winder and Raspberry Pi Pico are boards that cup has checked.

Rules: 1.0/00_scope.md 3.

Red test: cup::examples::the_pico_board_has_no_open_row.

The reference of the ADC is the 3.3 V supply behind a filter resistor: the range of the reading comes from the supply range of ~64F35PX (U-132), not from a nominal 3.3 V.
