+++
id = "01MAP52E1AYAWPTEBXEZKCVTKQ"
title = "A background task runs when nothing else is ready, and each one gets its turn"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:53Z"
updated = "2026-12-25T08:28:53Z"
idempotency_key = "plan-1-0-C-044"
aliases = ["plan C-044"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-rt/**", "conformance/quartzite/Q34240_*/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZG8S32VGD4ZSS1HV858E"

[[links]]
kind = "blocked-by"
target = "01MAP52AQDHMFRMJNGZ8QWNTMY"

[[acceptance]]
text = "`run filt() background;` runs in the idle loop below every level. Two background tasks take turns at their waits. A path through its loop that never waits is Q34240."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 20.1; 20.4.

Red test: conformance/quartzite/Q34240_background_never_suspends.

Codes: Q34240.

The test for work and the wait-for-interrupt instruction are one masked step, else a signal between them is slept over. A fixed circle, no levels. A background task has no deadline and no row, but its masked sections count.
