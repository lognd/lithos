+++
id = "01MAP5XC5VBNBH7M6BGZGT9A92"
title = "Two chained DMA channels fill the halves of a ring without a gap"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:36Z"
updated = "2026-12-25T08:43:36Z"
idempotency_key = "plan-1-0-H-217"
aliases = ["plan H-217"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/items/dma.rs", "creates:crates/quartzite/quartzite-mid/src/dma.rs", "creates:crates/quartzite/qz/tests/rp2040_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/dma.rs", "crates/quartzite/quartzite-mid/src/dma.rs", "crates/quartzite/qz/tests/rp2040_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5XAMAW46WYE76895AM0ZC"

[[links]]
kind = "blocked-by"
target = "01MAP5XBJ87S7BNBNR99SVMN65"

[[acceptance]]
text = "Two channels fill 2 x 96 samples in turn at 30,000 samples a second; the handler at the end of each writes the address of its half again while the other runs, within 3.2 ms; a late handler is an error event and no silent loss; a stop ends both channels before the ring is given back; at 500,000 samples a second no sample is lost either."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 22.2; E-Q10.

Red test: qz::rp2040_run::the_second_half_follows_the_first_without_a_gap.

Registers READ_ADDR, WRITE_ADDR, TRANS_COUNT, CTRL (CHAIN_TO, TREQ_SEL), INTS0, CHAN_ABORT. An abort can raise a stray interrupt (erratum RP2040-E13). ~GEP1PNY (C-033) makes the events and ~7K37NM0 (E-067) the task; here are start, refill and stop.
