+++
id = "01MAP5333HY725QK1BEYM3VKF0"
title = "Between `arm` and `fire` lies a wait on every way"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:15Z"
updated = "2026-12-25T08:29:15Z"
idempotency_key = "plan-1-0-E-074"
aliases = ["plan E-074"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34716*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEW94TKA5DH9WHZZ0FA8"

[[links]]
kind = "blocked-by"
target = "01MAP52TQ3HQ76SZCCDEZ6255P"

[[acceptance]]
text = "A body that arms and fires without a wait on one of its ways is Q34716 at `fire` and names the `arm`; with `await fire_cmd within 10s` on every way between them it is accepted; the case is full."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4.

Red test: conformance/quartzite/Q34716_arm_and_fire_one_release.

Codes: Q34716.

Rulings: E-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

The walk of 19.1a with one more fact for the handle: armed since the last wait. Where two ways meet, the worse one stays. One corrupted branch must not do both acts.
