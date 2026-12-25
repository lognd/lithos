+++
id = "01MAP53HQR2DVFMCXH5PJA66ME"
title = "lock (a, b) opens two objects at once, and every lock body has a time"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:30Z"
updated = "2026-12-25T08:29:30Z"
idempotency_key = "plan-1-0-C-063"
aliases = ["plan C-063"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/lower.rs", "conformance/quartzite/Q34601_*/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP514N0ZHKRB5XWXVTDFRRP"

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[acceptance]]
text = "`lock (a, b) { .. }` raises to the higher of the two ceilings once. A lock body without `budget` takes the computed time of its code; one whose time cannot be computed is Q34601 at the lock."
bound = false
+++

Part of: Data that contexts share is whole, fresh and touched for a bounded time.

Rules: 21.1; 21.3.

Red test: conformance/quartzite/Q34601_timing_lock_body_unbounded.

Codes: Q34601.

Rulings: C-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

body/latest.rs has a cycle estimate from body/cost.rs and Q64501; use the same numbers. Locks do not nest in 1.0 other than through this form or a callee whose ceiling is at or above.
