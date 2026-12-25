+++
id = "01MAP550YPMKVCEWAJFY8NDCPM"
title = "The cycles of a tick, a dispatch and a wait are printed, and a rise is a failed check"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:18Z"
updated = "2026-12-25T08:30:18Z"
idempotency_key = "plan-1-0-C-107"
aliases = ["plan C-107"]
labels = ["1.0", "area-c", "creates:crates/quartzite/qz/tests/runtime_cost.rs", "creates:conformance/quartzite/_toolchain/runtime_cost.tsv"]
scope = ["crates/quartzite/qz/tests/runtime_cost.rs", "conformance/quartzite/_toolchain/runtime_cost.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z71CSQHK1WAXQ5R210BG"

[[links]]
kind = "blocked-by"
target = "01MAP512Y046TN5H5E9NTHZZ3P"

[[links]]
kind = "blocked-by"
target = "01MAP53VTHP45QNEYXSHXPR4E2"

[[links]]
kind = "blocked-by"
target = "01MAP53YM0PWSEYD7FF76TA0S5"

[[acceptance]]
text = "A file in the repository holds for each core and each reference program the cycles of the tick, a dispatch, a resume and a masked copy. CI measures them on the emulator and fails when one is more than 5 percent over its entry."
bound = false
+++

Part of: The runtime of a Cortex-M4F keeps every release and stops at a late one.

Rules: 21.3; 28.

Red test: qz::runtime_cost.rs::the_tick_of_quad_fc_stays_under_its_limit.

The first entry is what the code costs on that day. Print the computed times beside the measured ones: a computed time below the measured one is a defect.
