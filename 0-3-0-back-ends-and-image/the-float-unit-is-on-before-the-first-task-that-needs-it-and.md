+++
id = "01MAP525VXY62K8H7B8T7AQY2N"
title = "The float unit is on before the first task that needs it, and an interrupt does not spoil its registers"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:45Z"
updated = "2026-12-25T08:45:46Z"
idempotency_key = "plan-1-0-B-047"
aliases = ["plan B-047"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/float.rs"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-emu/tests/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEKF75F4Y1S4MQXCES50"

[[links]]
kind = "blocked-by"
target = "01MAP522YFAFCDHFYXP8ZME682"

[[links]]
kind = "blocked-by"
target = "01MAP5247YYH3N8T5PG1226FH1"

[[links]]
kind = "blocked-by"
target = "01MAP5WH7EB1FDC707A6RFM58E"

[[acceptance]]
text = "The architecture file states the unit; `f32` on a part without one is refused, and a program without `f32` switches nothing on. With `fpu: save_in_isr(true)` a task keeps its floats when a handler with floats interrupts it at any instruction; the larger frame enters the stack bound."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 20.4; 24.3.

Red test: quartzite-mid::runtime::the_float_unit_is_on_before_the_first_task.

Defect 8: graph/mod.rs line 771 reads the unit from `runtime_default`, so a program without `fpu:` passes. Startup writes CPACR, `dsb`, `isb`, then default NaN in FPSCR and FPDSCR. The name `fpu_setup` leaves the list of checks that do not run.
