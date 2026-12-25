+++
id = "01MAP52SHKQC2F9JZHX90ASC2N"
title = "A device on the serial line sends bytes with its own clock error"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:05Z"
updated = "2026-12-25T08:45:54Z"
idempotency_key = "plan-1-0-V-039"
aliases = ["plan V-039"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/usart.rs", "creates:crates/quartzite/quartzite-world/src/terminal.rs", "creates:crates/quartzite/quartzite-world/tests/usart.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/quartzite-world/src/st/usart.rs", "crates/quartzite/quartzite-world/src/terminal.rs", "crates/quartzite/quartzite-world/tests/usart.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP5WW254T3SM41DJFX44SZ6"

[[acceptance]]
text = "A GPS line that a test sends at 115200 baud reaches the receive queue of quad_fc byte for byte when the sender runs 2 percent fast; at 6 percent framing errors are counted. When the queue is full the byte is lost that the queue rule names."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.3; 28.4.

Red test: quartzite-world::usart::a_fast_sender_is_read_up_to_its_limit.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The receiver samples each bit three times and decides by majority. IDLE and the receive time-out end a frame. An overrun has to be cleared or no further byte arrives.
