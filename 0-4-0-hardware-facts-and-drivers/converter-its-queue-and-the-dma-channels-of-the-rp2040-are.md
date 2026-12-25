+++
id = "01MAP5XAMAW46WYE76895AM0ZC"
title = "Converter, its queue and the DMA channels of the RP2040 are block files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:34Z"
updated = "2026-12-25T08:43:34Z"
idempotency_key = "plan-1-0-H-095"
aliases = ["plan H-095"]
labels = ["1.0", "area-h", "creates:packages/lib.raspberrypi/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.raspberrypi/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5XA07TNTC0803RB3S12C9"

[[acceptance]]
text = "The converter with divider, round robin, queue and flags, and the DMA with the registers of a channel, its chain, its request numbers and its error bits have every field with access kind, reset value and section; the width of each data register is a fact; a channel names the register alias that starts it."
bound = false
+++

Part of: The RP2040 is described by fact files that the drivers read.

Rules: 16.1b; 22.2.

Red test: quartzite-front::facts::a_channel_names_the_next_in_its_chain.

Data sheet chapters 2.5 and 4.9. The converter runs from the USB PLL at 48 MHz and needs 96 clocks for a sample. With ERR on, bit 15 of a queue word is the error of that sample. For ~DFT1GZD (C-031) to ~GEP1PNY (C-033) and ~PCFK9VK (E-066).
