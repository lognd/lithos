+++
id = "01MAP5X7TP219H3AY8MGF15G1V"
title = "The part file of the ATmega328P gives memory, pins, vectors, clock and reset causes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:31Z"
updated = "2026-12-25T08:43:31Z"
idempotency_key = "plan-1-0-H-073"
aliases = ["plan H-073"]
labels = ["1.0", "area-h", "creates:packages/lib.microchip/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.microchip/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5X7GVG6KQHPS9738X43GG"

[[acceptance]]
text = "32 KB of program memory, 2 KB of RAM, 1 KB of EEPROM, the pins of both packages with their functions, 26 vectors, the row for a crystal of 16 MHz, the four causes of MCUSR and the fuse bytes stand in the file, each with chapter and page; the region for a program ends below the boot loader of an Uno."
bound = false
+++

Part of: The ATmega328P and the ATmega32U4 are described by fact files that the drivers read.

Rules: 16.1b; 16.2.

Red test: quartzite-front::facts::the_atmega328p_has_26_vectors.

Data sheet of the ATmega328P (DS40002061). ~8TSCR9X (U-194) writes the cuprite half from the same tables. PD0 and PD1 belong to the USB bridge of the Uno. The boot loader takes 512 bytes at the top (BOOTSZ), its size is a fact of the board.
