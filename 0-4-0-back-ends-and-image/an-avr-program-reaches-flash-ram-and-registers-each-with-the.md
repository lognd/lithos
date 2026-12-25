+++
id = "01MAP53X42G34AJN4BCGV8PVHS"
title = "An AVR program reaches flash, RAM and registers each with the right instruction"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:41Z"
updated = "2026-12-25T08:46:02Z"
idempotency_key = "plan-1-0-B-054"
aliases = ["plan B-054"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/avr.rs", "creates:crates/quartzite/quartzite-native/tests/avr.rs"]
scope = ["crates/quartzite/quartzite-lir/src/verify.rs", "crates/quartzite/quartzite-native/src/avr.rs", "crates/quartzite/quartzite-native/tests/avr.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53VH2SYCFB3N5YH6KDTC8"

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
text = "A table in flash is read by `lpm` and takes no RAM; a register in reach of `in` and `out` is read and written by them, and one bit in reach of `sbi` is set by it. A 16-bit register is written high byte first and read low byte first, without an interrupt in between."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 24.1; 29.5.1.

Red test: quartzite-native::avr::a_table_stays_in_flash.

The space of an address in the low-level form says flash or data, so no pointer mixes them. The 16-bit registers of the timers share one TEMP byte with every handler: both bytes stand in one masked region (C-141). `sbi` on PIN toggles one bit.
