+++
id = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"
title = "Text leaves a serial port through a queue, one interrupt for each byte"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:07Z"
updated = "2026-12-25T08:43:07Z"
idempotency_key = "plan-1-0-H-121"
aliases = ["plan H-121"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/usart.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/qz/tests/serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WF1BF1EYZC2P8SPC12QV"

[[links]]
kind = "blocked-by"
target = "01MAP5WFB89ZAQE2EZH9BJPWWA"

[[acceptance]]
text = "With a queue of 8 bytes the driver takes `hello, world` and its newline in pieces, its handler stores one byte at each interrupt and switches its enable bit off when the queue is empty; the scripted registers of the emulator see the 13 bytes in order and no store while TXFNF is 0; the least spacing is 86.8 us at 115,200 baud 8N1."
bound = false
+++

Part of: A serial port sends and receives text, lines and frames, and a lost byte is an error.

Rules: 19.1; 20.2.

Red test: qz::serial::thirteen_bytes_leave_through_a_queue_of_eight.

~MKQXVMN (C-021) puts the handler into the vector table, ~5578J0Z (C-042) lets the task wait for room, ~778QGCX (E-063) reads `print`. Registers: CR1.TXFNFIE, ISR.TXFNF, TDR. Putting bytes in and setting the enable bit is one masked piece, or the last byte stays behind.
