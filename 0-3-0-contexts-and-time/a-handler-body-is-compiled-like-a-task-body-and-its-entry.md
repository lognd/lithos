+++
id = "01MAP52ADYK19Q9VB2BZJTSSR6"
title = "A handler body is compiled like a task body, and its entry clears the flag before the body runs"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:49Z"
updated = "2026-12-25T08:28:49Z"
idempotency_key = "plan-1-0-C-023"
aliases = ["plan C-023"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q07106_*/**", "conformance/quartzite/Q34707_*/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[links]]
kind = "blocked-by"
target = "01MAP5270KARRM0X0HG9N0AEV2"

[[acceptance]]
text = "The handler of `tim1.update` clears its flag and then runs its body; an update during the body enters it once more. An error that leaves the body is Q34707, and a source whose row has no enable bit is Q07106."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 20.2.

Red test: quartzite-mid::runtime.rs::a_handler_entry_clears_its_flag_before_its_body.

Codes: Q07106 Q34707.

A flag cleared after the body loses an edge. Where a read of the data register clears the flag, the row of the source says so and the entry writes nothing. A program never clears a flag by hand in 1.0.
