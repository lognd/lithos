+++
id = "01MAP5WW254T3SM41DJFX44SZ6"
title = "Received bytes wait in a queue, and a lost or broken byte is an error that the program answers"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:19Z"
updated = "2026-12-25T08:43:19Z"
idempotency_key = "plan-1-0-H-123"
aliases = ["plan H-123"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/usart.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/qz/tests/serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[acceptance]]
text = "`rx.read()` gives the oldest byte, `none` from an empty queue, and once `error.Lost`, `error.Frame` or `error.Parity` for what went wrong before the next byte; an overrun of the port is cleared, so that the next byte arrives; 1,000 bytes of a sender that is 2 percent fast arrive without an error."
bound = false
+++

Part of: A serial port sends and receives text, lines and frames, and a lost byte is an error.

Rules: 19.1; F-Q9.

Red test: qz::serial::a_full_queue_gives_lost_once.

Rulings: H-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: CR1.RXFNEIE, CR3.EIE, RDR, ISR.ORE FE PE NE, ICR. Read the flags before RDR: they belong to the byte that is read.
