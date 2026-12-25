+++
id = "01MAP52TQ3HQ76SZCCDEZ6255P"
title = "`fire` closes the fire pin for the stated time, and never after the hold time is over"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:06Z"
updated = "2026-12-25T08:29:06Z"
idempotency_key = "plan-1-0-E-073"
aliases = ["plan E-073"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52KR3002DDQQQTME1D991"

[[links]]
kind = "blocked-by"
target = "01MAP52NGBF25QR70CRC2A8WE6"

[[links]]
kind = "blocked-by"
target = "01MAP52RZ6M47GV78V59VSTN65"

[[acceptance]]
text = "`sq.fire(for: 50ms) catch { return; };` drives the fire pin for 50 ms and then opens both pins; when the hold time is over before it, the arm pin is open and `fire` ends in `error.Lapsed` without touching the fire pin, at every tick around the limit."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4.

Red test: quartzite-mid::body::fire_after_the_hold_time_ends_in_lapsed.

Rulings: E-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Defect 36: in the text `fire` after the generated disarm type-checks, does nothing and reports nothing. The test of the hold time and the store of the fire pin are one masked piece against the tick that ends the hold time.
