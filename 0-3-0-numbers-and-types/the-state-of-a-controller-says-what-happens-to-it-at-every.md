+++
id = "01MAP53GVPQZQK0J7Z40WHFBV1"
title = "The state of a controller says what happens to it at every mode that runs it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:29Z"
updated = "2026-12-25T08:29:29Z"
idempotency_key = "plan-1-0-N-085"
aliases = ["plan N-085"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "conformance/quartzite/Q26501_state_lifecycle_incomplete*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP52H292NJ0XD55PK2N18Z2"

[[acceptance]]
text = "`static st: PidState<..> = .zero on [mode.align.entry, mode.drive.entry, .disarm] -> init;` builds and is zero in the first release after each event; an entry that is missing is Q26501 and is named; both sides of the case run."
bound = false
+++

Part of: A stored mode does what its words say: debounce, hysteresis, restart.

Rules: 10.2; 20.1.

Red test: conformance/quartzite/Q26501_state_lifecycle_incomplete.

Codes: Q26501.

Rulings: N-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

`on .. -> init` after a static is exit 3 today (items/task.rs reads up to the value). The state is cleared by the task itself at its next release, never by the task that changes the mode.
