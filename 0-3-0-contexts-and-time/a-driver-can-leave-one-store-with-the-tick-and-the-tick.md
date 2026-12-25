+++
id = "01MAP52NGBF25QR70CRC2A8WE6"
title = "A driver can leave one store with the tick, and the tick makes it at its time"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:01Z"
updated = "2026-12-25T08:29:01Z"
idempotency_key = "plan-1-0-C-091"
aliases = ["plan C-091"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/later.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/later.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[acceptance]]
text = "`fire` of a one-shot leaves the closing store with a tick count; the tick makes it at that count and never earlier, also when the task that asked has ended; a second request for the same place before the first is due replaces it."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 19.4; 20.4.

Red test: quartzite-mid::later::a_store_left_with_the_tick_is_made_once.

For E-073: the igniter pin closes although nobody waits. One word of time and one of address for each place, in the static data of the driver; no queue. The time is ceil(d * f_max) + 1 ticks.
