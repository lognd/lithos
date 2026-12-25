+++
id = "01M9QJGBJ5TCPW25CBYMGAZK5E"
title = "Slice 2 WP-M3: generated units (boot, tick, dispatch, expiry, panic), boot plan, lower"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T11:27:13Z"
updated = "2026-12-25T06:37:21Z"
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-mid/tests/units.rs"]

[[acceptance]]
text = "Given a Blinky-shaped runtime plan, when the generated units are lowered, then they pass verify_all, hold no mask intrinsic or float, and two lowerings give equal LIR text (rows 95, 96)"
bound = true

[[acceptance]]
text = "Given the generated units in the interpreter, when the early phase runs in a reset run, then it reads no uninitialised RAM; when the tick is entered 500 times, then only the 500th entry stores the pend sequence; and the boot plan names every bound vector and no other (rows 92 to 94)"
bound = true
+++

Package WP-M3 of docs/notes/slice2_plan.md section 8: stage 6 for the generated units of 29.5.5 (rt.boot, rt.expiry, rt.tick, rt.dispatch.<k>, rt.panic), the BootPlan and lower. Rows 92 to 96.
