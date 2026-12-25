+++
id = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"
title = "An AVR image starts its program: `jmp` table, stack pointer, `.data` from flash, `.bss` zero"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:43Z"
updated = "2026-12-25T08:46:03Z"
idempotency_key = "plan-1-0-B-055"
aliases = ["plan B-055"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-rt/src/lib.rs", "crates/quartzite/quartzite-rt/tests/startup.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53X42G34AJN4BCGV8PVHS"

[[links]]
kind = "blocked-by"
target = "01MAP53XDJCWCVFRSM2P4MF6JC"

[[links]]
kind = "blocked-by"
target = "01MAP5X7TP219H3AY8MGF15G1V"

[[links]]
kind = "blocked-by"
target = "01MAP5X9P9K4F7RCCR3MR5TSC2"

[[acceptance]]
text = "The image of a program with a `static` of each kind runs from reset to its entry in the emulator. Each word pair of the table at address 0 is a `jmp` to the bound handler or to the panic path, and the table has as many as the data sheet lists for the part."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 20.3; 24.2; 29.5.5.

Red test: quartzite-rt::startup::an_avr_image_reaches_its_entry.

`arch_facts` in quartzite-rt knows avr but writes the table as addresses; on AVR a slot is code. Set the stack pointer first: a boot loader leaves its own. The word `sp_set` of the low-level form is for this.
