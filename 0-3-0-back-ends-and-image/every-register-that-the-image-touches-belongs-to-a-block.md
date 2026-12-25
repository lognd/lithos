+++
id = "01MAP53CAVF0HR41SWCX3MRT37"
title = "Every register that the image touches belongs to a block that the program or the runtime claimed"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:29:24Z"
updated = "2026-12-25T08:29:24Z"
idempotency_key = "plan-1-0-B-096"
aliases = ["plan B-096"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-mid/tests/ledger.rs"]
scope = ["crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/tests/source.rs", "crates/quartzite/quartzite-mid/tests/ledger.rs"]

[[acceptance]]
text = "A walk over all units lists the address of each register access; one that is not known at the build or lies outside the claimed blocks stops the build as a defect of the tool with unit and line. A planted store to a timer that nobody claimed and a planted word of RAM without an owner are found."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 20.0; 39.2.

Red test: quartzite-mid::ledger::a_store_to_a_timer_nobody_claimed_stops_the_build.

It is `ledger_escape` on the list of checks not run. qz/tests/source.rs (line 685) does it for the accesses of its runs only. An address is a constant, or a constant and an index with a known range. The two faults have names in Q84420.
