+++
id = "01MAP507R1D4A5BQQP7VG506MR"
title = "A timer, a vector or a watchdog has one owner: the runtime, the `watchdog` line or one claim"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:41Z"
updated = "2026-12-25T08:27:41Z"
idempotency_key = "plan-1-0-C-013"
aliases = ["plan C-013"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/src/facts/**", "conformance/quartzite/Q43002_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[acceptance]]
text = "`board.tim6.claim(..)` beside `tick: periodic(board.tim6, ..)`, a claim of the watchdog that the `watchdog` line names, and one timer in two runtime entries are each Q43002 at the second place, naming the owner. `board.spare(n)` never gives a vector whose peripheral the program claims."
bound = false
+++

Part of: Run lines are read in full and each context has one record.

Rules: 20.3; 20.4.

Red test: conformance/quartzite/Q43002_resource_consumed_by_runtime.

Codes: Q43002.

`one_owner` in graph/mod.rs looks at pins only (Q43001). Tick and budget timer on one timer end as a tool defect today, exit 3. Say in 20.4 what a spare vector is: one that no claim, arrow or runtime entry uses.
