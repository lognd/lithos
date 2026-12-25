+++
id = "01MAP5270KARRM0X0HG9N0AEV2"
title = "An arrow from a source of the part to a handler is read, bound once and checked"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:46Z"
updated = "2026-12-25T08:45:46Z"
idempotency_key = "plan-1-0-C-022"
aliases = ["plan C-022"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q03306_*/**", "conformance/quartzite/Q33301_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[links]]
kind = "blocked-by"
target = "01MAP5WVR5RM79WK4SHWM20FGK"

[[acceptance]]
text = "`board.tim1.update -> on_upd() budget 2us;` is accepted and its handler stands in the vector table. A misspelled source is Q03306 with the list of sources; a second arrow on one source, or an arrow on a source that a driver owns, is Q33301 naming the first owner."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 20.2; 22.2.

Red test: conformance/quartzite/Q03306_vector_unknown.

Codes: Q03306 Q33301.

Today only `<adc take>.eos -> run` is read (items/task.rs). A handler without a written deadline has its spacing as deadline. The case Q33301 uses a `source` item: write it with a timer source.
