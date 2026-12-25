+++
id = "01MAP53VTHP45QNEYXSHXPR4E2"
title = "The AVR core of the emulator takes interrupts, sleeps and counts its cycles"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:40Z"
updated = "2026-12-25T08:29:40Z"
idempotency_key = "plan-1-0-B-082"
aliases = ["plan B-082"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/src/avr.rs", "creates:crates/quartzite/quartzite-emu/tests/avr.rs"]
scope = ["crates/quartzite/quartzite-emu/src/avr.rs", "crates/quartzite/quartzite-emu/tests/avr.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z2WFY3JZMBQWNXJPJDBR"

[[links]]
kind = "blocked-by"
target = "01MAP4Z71CSQHK1WAXQ5R210BG"

[[links]]
kind = "blocked-by"
target = "01MAP53TGQ6501EETS3C286J76"

[[acceptance]]
text = "Of the pending vectors the lowest enters, with the cycles that the data sheet states; one instruction runs after `sei` and after `reti` before the next entry; `sleep` ends on an interrupt. A run of 1,000 drawn instructions takes the sum of the cycles in the table."
bound = false
+++

Part of: The emulator has the cores of AVR and of the Cortex-M0+.

Rules: 20.2; 20.4; 29.5.1.

Red test: quartzite-emu::avr::one_instruction_runs_after_the_enable.

Read the chapters on reset and interrupt handling and on sleep in the data sheet of the ATmega328P: cycles of the entry, more after a sleep, flags cleared by the entry. Write access to a register is seen by its model in the same cycle.
