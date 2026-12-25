+++
id = "01MAP52GFEVV4H8TNSGG7FSGXV"
title = "An edge arrow has a least spacing, stated by the part or written, and the runtime keeps a written one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:56Z"
updated = "2026-12-25T08:45:49Z"
idempotency_key = "plan-1-0-C-025"
aliases = ["plan C-025"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q34712_*/**", "conformance/quartzite/Q34810_*/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNXPKHMVRG0NZQMC3X5B"

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[links]]
kind = "blocked-by"
target = "01MAP5WV3Q49RYJZW7VTGEEW8B"

[[links]]
kind = "blocked-by"
target = "01MAP5WVR5RM79WK4SHWM20FGK"

[[links]]
kind = "blocked-by"
target = "01MAP5WZF7N94Y8FTP7Z7SVEDT"

[[acceptance]]
text = "`board.btn.falling -> on_edge() every >= 5ms budget 2us;` is accepted; without a spacing, written or stated by the part that drives the net, it is Q34712. After an entry the line is masked and the tick opens it again no earlier than 5 ms later. A source that loses data by the mask, a receive register, is Q34810."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 20.1; 22.3.

Red test: conformance/quartzite/Q34712_storm_unhandled.

Codes: Q34712 Q34810.

Rulings: C-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

The line opens after ceil(d/T) + 1 ticks. A tick of 1 kHz cannot keep an edge each 1 ms: there the rate is a fact of the part (data-ready of an IMU). The report prints that edges inside d + 2 ticks are dropped. Respell the case.
