+++
id = "01MAP5X0391JFKVPSQ18PEK5YR"
title = "A DMA channel moves a buffer, and gives it back only after it has stopped"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:24Z"
updated = "2026-12-25T08:43:24Z"
idempotency_key = "plan-1-0-H-194"
aliases = ["plan H-194"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/items/dma.rs", "creates:crates/quartzite/quartzite-mid/src/dma.rs", "creates:crates/quartzite/qz/tests/dma_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/dma.rs", "crates/quartzite/quartzite-mid/src/dma.rs", "crates/quartzite/qz/tests/dma_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP50QRCMW95055098T0TQFB"

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WF1BF1EYZC2P8SPC12QV"

[[links]]
kind = "blocked-by"
target = "01MAP5WXKS8A8VKW11AMTCEPYK"

[[acceptance]]
text = "`ch.start(to: buf, from: rx.rxd)` on the G474 sets request, addresses, count and direction before EN; `wait()` ends at the last byte; `cancel()` clears EN, waits until it reads 0 and gives the count that was moved; a bus error is `error.Bus`; a circular start goes on, with a flag at the half and at the end."
bound = false
+++

Part of: CAN frames and blocks of memory move by drivers with stated limits.

Rules: 19.1a; 22.2.

Red test: qz::dma_run::cancel_waits_until_the_channel_is_off.

Release 8 has the headers of start, wait, finish and cancel. Registers: CCRx, CNDTRx, CPARx, CMARx, ISR, IFCR and DMAMUX CxCR. H-126 and ~GEP1PNY (C-033) use the circular start. A barrier stands before EN: what the core wrote has to be in memory first.
