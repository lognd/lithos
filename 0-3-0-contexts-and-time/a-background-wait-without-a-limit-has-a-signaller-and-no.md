+++
id = "01MAP52N77BMQ8JZVRRZGTS8P5"
title = "A background wait without a limit has a signaller, and no ring of background tasks wait for each other"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:00Z"
updated = "2026-12-25T08:29:00Z"
idempotency_key = "plan-1-0-C-045"
aliases = ["plan C-045"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q34215_*/**", "conformance/quartzite/Q34220_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEW94TKA5DH9WHZZ0FA8"

[[links]]
kind = "blocked-by"
target = "01MAP52E1AYAWPTEBXEZKCVTKQ"

[[acceptance]]
text = "`await go;` in a background task is accepted when a handler, a driver, a task with a deadline, or a background task that cannot be stuck itself signals `go`. No signaller, or two background tasks that signal only each other, are Q34220 and the message names the ring. A second waiter on one object is Q34215."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 21.1; 39.2.

Red test: conformance/quartzite/Q34220_wait_no_wake_action.

Codes: Q34215 Q34220.

Rulings: C-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Least set: all but background tasks are good; a background task is good when each of its waits without a limit has a good signaller; the rest is refused. Make the ring a second refuse side. Nothing else of the check C1 of 21.1 is built.
