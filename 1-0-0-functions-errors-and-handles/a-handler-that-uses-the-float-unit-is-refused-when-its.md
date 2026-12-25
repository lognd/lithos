+++
id = "01MAP54SDX6C44D01QXKBF4HNC"
title = "A handler that uses the float unit is refused when its registers are not saved"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:10Z"
updated = "2026-12-25T08:30:10Z"
idempotency_key = "plan-1-0-E-054"
aliases = ["plan E-054"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34005*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5247YYH3N8T5PG1226FH1"

[[links]]
kind = "blocked-by"
target = "01MAP525VXY62K8H7B8T7AQY2N"

[[links]]
kind = "blocked-by"
target = "01MAP52A4Q99A08SCGNR9QTXJR"

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[links]]
kind = "blocked-by"
target = "01MAP52EKWRG87N2YJJSATQ4P7"

[[acceptance]]
text = "`m.write(m.read() * 1.5)` on a `shared f32` in a handler is Q34005 with `fpu: save_in_isr(false)` and accepted with `true`; both sides of the case pass."
bound = false
+++

Part of: Whether a function waits is known where it is called.

Rules: 15.1; 20.4.

Red test: conformance/quartzite/Q34005_effect_fpu_in_interrupt_unsaved.

Codes: Q34005.

The effect `fpu` rises through calls as `waits` does. On a part without a float unit nothing has it.
