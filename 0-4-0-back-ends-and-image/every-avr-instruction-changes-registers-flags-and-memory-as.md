+++
id = "01MAP53TGQ6501EETS3C286J76"
title = "Every AVR instruction changes registers, flags and memory as the manual says"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:39Z"
updated = "2026-12-25T08:29:39Z"
idempotency_key = "plan-1-0-B-081"
aliases = ["plan B-081"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/src/avr.rs", "creates:crates/quartzite/quartzite-emu/tests/avr.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/src/avr.rs", "crates/quartzite/quartzite-emu/tests/avr.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[links]]
kind = "blocked-by"
target = "01MAP53T7B1BZ6NRVDWD7XV7BR"

[[acceptance]]
text = "Sums, differences, logic and shifts of bytes equal a second formula for all 65,536 pairs and both carries, flags included. `mul`, `adiw`, `lpm`, loads with each pointer form, `push`, calls, returns, skips and bit instructions follow the manual on drawn states."
bound = false
+++

Part of: The emulator has the cores of AVR and of the Cortex-M0+.

Rules: 29.5.1; 29.5.4.

Red test: quartzite-emu::avr::a_byte_sum_has_the_flags_of_the_formula.

One address space for registers, I/O and RAM; the models of V-055 see the data address. A skip over an instruction of two words skips both. H, S and V of SREG are easy to get wrong: take the formulas of the manual, test against wider integers.
