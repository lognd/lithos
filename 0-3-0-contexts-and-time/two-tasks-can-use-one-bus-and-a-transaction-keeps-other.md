+++
id = "01MAP52HYFE7JDCZC9J63MJWG3"
title = "Two tasks can use one bus, and a transaction keeps other users away until it ends"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:57Z"
updated = "2026-12-25T08:28:57Z"
idempotency_key = "plan-1-0-C-049"
aliases = ["plan C-049"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/waits.rs"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/waits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[acceptance]]
text = "Two tasks of different levels read two parts on i2c1. While a transaction runs, no task at or below the ceiling of the bus runs, handlers and higher tasks do, and the ceiling falls at its end, its error or its limit."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 12.3; 21.1.

Red test: quartzite-mid::waits.rs::no_task_at_or_below_the_ceiling_runs_during_a_transaction.

The ceiling is a word that the dispatchers look at; the mask of the core is not raised during a wait. 12.3 on a tick of 1 kHz gives 2 ms, too long for the 1 ms loop of quad_fc: SPI must state its own longest time.
