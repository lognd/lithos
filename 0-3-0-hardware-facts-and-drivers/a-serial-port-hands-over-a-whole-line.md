+++
id = "01MAP5X3MJ31ZX6NW42TE60GYM"
title = "A serial port hands over a whole line"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:27Z"
updated = "2026-12-25T08:43:27Z"
idempotency_key = "plan-1-0-H-124"
aliases = ["plan H-124"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/usart.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/qz/tests/serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52MB1ZNJ30PP90FXDECS5"

[[links]]
kind = "blocked-by"
target = "01MAP5WW254T3SM41DJFX44SZ6"

[[acceptance]]
text = '`rx.read_line(&mut buf)` gives the length of the next line without its end, `none` while no line is complete; `\n`, `\r` and both together end a line; a line that is longer than the buffer is `error.TooLong` once, and the next line is whole again; a lost byte inside a line makes that line `error.Lost`.'
bound = false
+++

Part of: A serial port sends and receives text, lines and frames, and a lost byte is an error.

Rules: 19.1.

Red test: qz::serial::a_line_after_one_that_was_too_long_is_whole.

Rulings: H-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Users: the consoles of apogee_fc (~1HHKNTS (D-135)) and winder (~V33K9W9 (D-155)). The bytes lie in the queue of ~FX44SZ6 (H-123), the call copies them into the buffer of the task, so nobody holds a piece of the queue. No echo and no editing in 1.0.
