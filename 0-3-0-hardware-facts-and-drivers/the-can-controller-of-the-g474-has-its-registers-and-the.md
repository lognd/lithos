+++
id = "01MAP5WZ5AGA53K9QV9N5ZZDGG"
title = "The CAN controller of the G474 has its registers and the layout of its message memory"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:23Z"
updated = "2026-12-25T08:43:23Z"
idempotency_key = "plan-1-0-H-054"
aliases = ["plan H-054"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[links]]
kind = "blocked-by"
target = "01MAP5WG9NFPGND2G2XJGP4JN2"

[[acceptance]]
text = "FDCAN1 has the registers of setup, bit time, filters, both receive queues, transmit buffers and errors with all fields; the layout gives address, size and count of filters, queue elements and transmit buffers; a test with scripted registers writes and reads a frame of 8 bytes at the offsets of the manual."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 16.1b.

Red test: quartzite-front::facts::a_message_element_lies_at_its_offset.

RM0440 chapter on FDCAN. On the G4 the memory has a fixed layout (three elements in each queue, three transmit buffers), unlike the H7: copy nothing from there. The setup registers can be written only while CCE and INIT are set.
