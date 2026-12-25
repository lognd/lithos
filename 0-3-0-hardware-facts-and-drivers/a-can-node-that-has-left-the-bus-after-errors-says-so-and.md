+++
id = "01MAP5X4JKWE9VQ1VB11YDST0Z"
title = "A CAN node that has left the bus after errors says so and comes back by the standard"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:28Z"
updated = "2026-12-25T08:43:28Z"
idempotency_key = "plan-1-0-H-193"
aliases = ["plan H-193"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-mid/src/can.rs", "creates:crates/quartzite/qz/tests/can_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/can.rs", "crates/quartzite/qz/tests/can_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5X30TCHHRSANY2CCMK6P1"

[[acceptance]]
text = "`can.state()` is `.ok`, `.passive` or `.off`; a node that is alone stays `.passive` and goes on trying; in `.off` each send is `error.Off`, the driver starts the way back at once and is on the bus again after 128 times 11 free bits, 5.6 ms at 250 kbit/s; a second fall counts anew."
bound = false
+++

Part of: CAN frames and blocks of memory move by drivers with stated limits.

Rules: 12.x.

Red test: qz::can_run::a_node_that_is_off_comes_back.

Rulings: H-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: PSR.EP BO LEC, ECR, CCCR.INIT. The block sets INIT by itself when it goes off, and clearing it starts the way back. A missing acknowledge raises no error count above 128, so a lone node never goes off. For ~1B146A8 (D-144).
