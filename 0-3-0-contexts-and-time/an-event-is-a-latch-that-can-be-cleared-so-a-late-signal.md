+++
id = "01MAP53HEGD4W26T2AFEACYFWV"
title = "An event is a latch that can be cleared, so a late signal does not meet the next wait"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:29Z"
updated = "2026-12-25T08:29:29Z"
idempotency_key = "plan-1-0-C-047"
aliases = ["plan C-047"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/waits.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/waits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEW94TKA5DH9WHZZ0FA8"

[[acceptance]]
text = "After a wait that ended at its limit, a signal that comes late stays in the latch; `e.clear();` before the next request drops it and the next `await e` waits for the next signal. Two signals before a wait count as one, and the page says so."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 21.1.

Red test: quartzite-mid::waits.rs::a_cleared_event_waits_for_the_next_signal.

Rulings: C-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

Defect 124 of 21.1 line 13: start, wait with a limit, stop. The word `coalesce` is not read in 1.0.
