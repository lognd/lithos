+++
id = "01MAP5X30TCHHRSANY2CCMK6P1"
title = "CAN frames go out lowest id first and come in through one filter, with id, length and data"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:27Z"
updated = "2026-12-25T08:43:27Z"
idempotency_key = "plan-1-0-H-192"
aliases = ["plan H-192"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/items/can.rs", "creates:crates/quartzite/quartzite-mid/src/can.rs", "creates:crates/quartzite/qz/tests/can_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/can.rs", "crates/quartzite/quartzite-mid/src/can.rs", "crates/quartzite/qz/tests/can_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP52MB1ZNJ30PP90FXDECS5"

[[links]]
kind = "blocked-by"
target = "01MAP5X1CAP0F8P2SJ2TVY91CB"

[[acceptance]]
text = "`let (tx, rx) = board.fdcan1.claim(bitrate: 250kbaud, .., filter: 0x200..=0x20F).split();` `tx.send(id, &bytes)` puts a frame into a free buffer or waits for one with a limit, `rx.read()` gives the oldest frame, `none`, or `error.Lost` once after an overrun; an id outside the range never reaches the program."
bound = false
+++

Part of: CAN frames and blocks of memory move by drivers with stated limits.

Rules: 12.x; 19.1.

Red test: qz::can_run::a_frame_with_a_filtered_id_is_not_seen.

Rulings: H-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: TXBAR, TXFQS, RXF0S, RXF0A, IR, IE, RXGFC and the message memory. TFQM = 1: the smallest id goes first, so no queue in front of the bus turns priorities round. Classic frames of up to 8 bytes; longer and faster ones are 1.x.
