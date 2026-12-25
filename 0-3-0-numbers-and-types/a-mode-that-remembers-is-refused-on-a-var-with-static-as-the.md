+++
id = "01MAP53RWAGKBS1QMKYW417S2P"
title = "A mode that remembers is refused on a `var`, with `static` as the fix"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:37Z"
updated = "2026-12-25T08:29:37Z"
idempotency_key = "plan-1-0-N-086"
aliases = ["plan N-086"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "conformance/lithos/R25610_stateful_mode_on_var/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFEAEATKPBB8T4XWV5MB"

[[links]]
kind = "blocked-by"
target = "01MAP51YWS3QSXX4KNR7PPXC30"

[[acceptance]]
text = "`var pressed: bool debounce(20ms) = false;` is R25610 at the mode, the same line with `static` is accepted, and `var n: u8 sat = 0;` stays legal."
bound = false
+++

Part of: A stored mode does what its words say: debounce, hysteresis, restart.

Rules: 10.2.

Red test: conformance/lithos/R25610_stateful_mode_on_var.

Codes: R25610.
