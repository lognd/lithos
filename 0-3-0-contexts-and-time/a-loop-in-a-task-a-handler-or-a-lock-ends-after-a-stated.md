+++
id = "01MAP52AQDHMFRMJNGZ8QWNTMY"
title = "A loop in a task, a handler or a lock ends after a stated count, and the end by count is handled"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:50Z"
updated = "2026-12-25T08:28:50Z"
idempotency_key = "plan-1-0-C-064"
aliases = ["plan C-064"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q34203_*/**", "conformance/quartzite/Q34204_*/**", "conformance/quartzite/Q34213_*/**", "conformance/quartzite/Q34242_*/**", "conformance/quartzite/Q34245_*/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5280GGR6HM5ZRAHG8TABZ"

[[acceptance]]
text = "`for i in 0..200` and `while c bound 16 { .. } orelse ..` are accepted. `loop` without a bound is Q34203 in a task with a deadline, Q34204 in a lock, Q34213 when it waits; a count that runs out without an answer is Q34245; `continue` outside a loop is Q34242."
bound = false
+++

Part of: Data that contexts share is whole, fresh and touched for a bounded time.

Rules: 21.3.

Red test: conformance/quartzite/Q34203_loop_unbounded_in_budgeted.

Codes: Q34203 Q34204 Q34213 Q34242 Q34245.

No body reads a loop today: task bodies refuse it (items/body.rs), a function with a loop is read and has no image. A whole body that never ends is Q34203 too, and the rule holds for every section that keeps a ceiling.
