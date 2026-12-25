+++
id = "01MAP52G63CM156PQTKD62SR87"
title = "The DMA controller moves data between memory and blocks on its own cycles"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:28:55Z"
updated = "2026-12-25T08:45:48Z"
idempotency_key = "plan-1-0-V-038"
aliases = ["plan V-038"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/dma.rs", "creates:crates/quartzite/quartzite-world/tests/dma.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/dma.rs", "crates/quartzite/quartzite-world/tests/dma.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52B3DEESXGRKWX02Y199R"

[[links]]
kind = "blocked-by"
target = "01MAP52BCGC7S9GS641A609QTW"

[[links]]
kind = "blocked-by"
target = "01MAP5WXKS8A8VKW11AMTCEPYK"

[[links]]
kind = "blocked-by"
target = "01MAP5X0391JFKVPSQ18PEK5YR"

[[acceptance]]
text = "A receive of 64 bytes from SPI lands in the buffer byte by byte, one at each request, and the half and full flags rise at byte 32 and 64. A disable in the middle stops after the current transfer and the count register holds the bytes that are left."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 19.4; 24.1.

Red test: quartzite-world::dma::a_disable_leaves_the_right_count.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The core must be able to see a half-filled buffer: copy at the cycle of each request, never all at the end. The request routing (DMAMUX) is a block of its own on the G4.
