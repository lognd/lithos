+++
id = "01MAP52V9FSAFPD1TAMWF8M7V6"
title = "A CAN bus with a second node carries frames, acknowledges and errors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:07Z"
updated = "2026-12-25T08:45:54Z"
idempotency_key = "plan-1-0-V-040"
aliases = ["plan V-040"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/fdcan.rs", "creates:crates/quartzite/quartzite-world/src/can_bus.rs", "creates:crates/quartzite/quartzite-world/tests/fdcan.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/fdcan.rs", "crates/quartzite/quartzite-world/src/can_bus.rs", "crates/quartzite/quartzite-world/tests/fdcan.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP5WZ5AGA53K9QV9N5ZZDGG"

[[links]]
kind = "blocked-by"
target = "01MAP5X30TCHHRSANY2CCMK6P1"

[[acceptance]]
text = "A frame of quad_fc at 500 kbit/s reaches the second node with id, length and data after the bit count of ISO 11898-1 with stuffing. Without a second node nothing acknowledges and the sender ends in error passive; of two senders the lower id wins."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.3.

Red test: quartzite-world::fdcan::a_lone_node_gets_no_acknowledge.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The buffers sit in a message memory with a fixed layout on the G4, not in registers. Work on frames, not on single bits, but count the stuff bits for the time.
