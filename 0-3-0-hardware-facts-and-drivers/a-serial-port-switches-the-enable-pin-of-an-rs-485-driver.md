+++
id = "01MAP5X3YHSAXBTRZJ1VA86YQM"
title = "A serial port switches the enable pin of an RS-485 driver around each answer"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:27Z"
updated = "2026-12-25T08:43:27Z"
idempotency_key = "plan-1-0-H-125"
aliases = ["plan H-125"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/usart.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/qz/tests/serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[links]]
kind = "blocked-by"
target = "01MAP5WHH1ZF3BMKH05M4G49PY"

[[acceptance]]
text = "On grow_node the net bound `as usart2.de` is high from a bit time before the first start bit to the end of the last stop bit, by the hardware of the port; `print` and `write` need no word for it; a port with a `de` net whose level is asserted low takes the polarity from the board; after the last byte the line is free within one bit time."
bound = false
+++

Part of: A serial port sends and receives text, lines and frames, and a lost byte is an error.

Rules: 19.1.

Red test: qz::serial::the_driver_enable_covers_the_whole_answer.

Registers: CR3.DEM and DEP, CR1.DEAT and DEDT; they are writable only while UE is 0. pa1 is usart2.de on the board already. The pull-down on that net holds the driver off until the port is claimed.
