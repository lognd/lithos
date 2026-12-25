+++
id = "01MAP4ZEW94TKA5DH9WHZZ0FA8"
title = "await takes an event, a shared condition or a queue, and every writer of it wakes the waiter"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:16Z"
updated = "2026-12-25T08:27:16Z"
idempotency_key = "plan-1-0-C-046"
aliases = ["plan C-046"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/shared.rs", "conformance/quartzite/Q34214_*/**", "conformance/quartzite/Q34218_*/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[acceptance]]
text = "`await level.read() > 2 within 1ms orelse return;` goes on after the write that makes it true, whatever context writes. A condition that reads no shared object is Q34214; one that reads a pin or a register is Q34218 and names `poll_until`."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 21.1.

Red test: conformance/quartzite/Q34214_await_cond_reads_no_shared.

Codes: Q34214 Q34218.

Rulings: C-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The waiter tests its condition again after each wake. A writer stores first and then looks for a waiter, both in one masked step, so no write between test and wait is lost.
