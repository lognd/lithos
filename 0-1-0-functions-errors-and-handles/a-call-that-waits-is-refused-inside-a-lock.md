+++
id = "01MAP4ZMSYHANR9R4A6R9ASYMH"
title = "A call that waits is refused inside a lock"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:22Z"
updated = "2026-12-25T08:27:22Z"
idempotency_key = "plan-1-0-E-051"
aliases = ["plan E-051"]
labels = ["1.0", "area-e", "creates:conformance/quartzite/Q34006_effect_waits_in_lock__print/**"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34006_effect_waits_in_lock/**", "conformance/quartzite/Q34006_effect_waits_in_lock__print/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKCTPT4CDKANN778QGCX"

[[acceptance]]
text = '`lock c { out.print("x"); }` is Q34006 at `print`, and the same line behind the lock is accepted: both sides of the new case __print pass; the base case passes as soon as `await` is read.'
bound = false
+++

Part of: Whether a function waits is known where it is called.

Rules: 15.1; 21.1.

Red test: conformance/quartzite/Q34006_effect_waits_in_lock__print.

Codes: Q34006.

The red test is a `print` inside a lock. The base case of Q34006 writes `await e within d` and runs when ~HZZ0FA8 (C-046) is done.
