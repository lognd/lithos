+++
id = "01MAP5WZF7N94Y8FTP7Z7SVEDT"
title = "An edge of a pin is a source, and two pins on one line are refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:23Z"
updated = "2026-12-25T08:43:23Z"
idempotency_key = "plan-1-0-H-104"
aliases = ["plan H-104"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q03302*/**", "conformance/quartzite/Q03307*/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[links]]
kind = "blocked-by"
target = "01MAP5WVR5RM79WK4SHWM20FGK"

[[acceptance]]
text = "`board.btn.falling` and `board.imu_int.rising` set port selector, edge and mask of their lines; pins number 6 of two ports are Q03302 at the second arrow and the message lists free pins; an edge on a net that a part drives as a level is Q03307 with the form that reads it; both cases run on both sides."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 5.1; 22.3.

Red test: conformance/quartzite/Q03302_exti_line_shared.

Codes: Q03302 Q03307.

C owns arrows, spacing and mask (~9N0AEV2 (C-022) to ~G7FSGXV (C-025)); here is the line behind the name. Order: selector, edge, clear pending, mask, or the change of the selector makes an edge of its own. Level or pulse is a word in the file of the part.
