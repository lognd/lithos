+++
id = "01MAP5X7GVG6KQHPS9738X43GG"
title = "The file of the AVR core states widths, vectors, masking and cycles"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:31Z"
updated = "2026-12-25T08:43:31Z"
idempotency_key = "plan-1-0-H-072"
aliases = ["plan H-072"]
labels = ["1.0", "area-h", "creates:packages/lib.microchip/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.microchip/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WSTXH4Z6C9GR2H0316F7"

[[acceptance]]
text = "avr8.qzp gives registers and pointers, one handler level, the status register with its interrupt bit, vectors as jumps of 4 bytes, the word of the program memory, entry and return of an interrupt, and the cycles of each instruction that the back end emits; 20 instructions drawn at random agree with the manual."
bound = false
+++

Part of: The ATmega328P and the ATmega32U4 are described by fact files that the drivers read.

Rules: 16.1b; B-Q3.

Red test: quartzite-front::facts::the_avr_core_has_one_handler_level.

AVR Instruction Set Manual (DS40002198); data sheets of both parts, chapter on the CPU core with the interrupt response time, which is not the same for both. For ~DZAJTW8 (C-141), ~Z6ANZN2 (E-118) and the AVR tickets of area B.
