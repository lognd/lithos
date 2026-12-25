+++
id = "01MAP5X3AHH7SYMM337FAS6GFX"
title = "A receiver that fills a ring by DMA hands over what came before a pause of the line"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:27Z"
updated = "2026-12-25T08:43:27Z"
idempotency_key = "plan-1-0-H-126"
aliases = ["plan H-126"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/usart.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/qz/tests/serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WW254T3SM41DJFX44SZ6"

[[links]]
kind = "blocked-by"
target = "01MAP5X0391JFKVPSQ18PEK5YR"

[[acceptance]]
text = "`board.usart1.claim(baud: 420_000, frame: .8n1, rx_ring: 128, idle: 10bits)` runs a circular DMA channel; `rx.read_until_idle(&mut buf)` gives the length of the oldest frame that a pause ended, `none` if there is none, `error.Lost` once when the ring was full; `idle: 3.5chars` at 19,200 baud 8N1 is 1.82 ms; no interrupt comes for a single byte."
bound = false
+++

Part of: A serial port sends and receives text, lines and frames, and a lost byte is an error.

Rules: 19.1; 22.2.

Red test: qz::serial::two_frames_with_a_pause_are_two_frames.

Rulings: H-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: CR3.DMAR, RTOR, CR2.RTOEN, ISR.RTOF, CNDTR for the write position. At 420,000 baud a byte comes every 23.8 us: 64 bytes are one interrupt in place of 64. Users: CRSF in quad_fc (~668TKSG (D-124)), Modbus in grow_node (~DCVNWNR (D-143)).
