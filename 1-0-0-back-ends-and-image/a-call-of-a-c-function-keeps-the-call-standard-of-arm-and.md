+++
id = "01MAP54V49CJ3WFHPWWRMHA02N"
title = "A call of a C function keeps the call standard of Arm, and its float registers are saved or refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:12Z"
updated = "2026-12-25T08:30:12Z"
idempotency_key = "plan-1-0-B-123"
aliases = ["plan B-123"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/import.rs", "creates:crates/quartzite/quartzite-native/tests/calls.rs", "creates:conformance/quartzite/Q98003_fp_instruction_without_fpu/**"]
scope = ["crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-link/src/import.rs", "crates/quartzite/quartzite-native/tests/calls.rs", "conformance/quartzite/Q98003_fp_instruction_without_fpu/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5247YYH3N8T5PG1226FH1"

[[links]]
kind = "blocked-by"
target = "01MAP525VXY62K8H7B8T7AQY2N"

[[links]]
kind = "blocked-by"
target = "01MAP54QTQ89CVN916CWCMV61J"

[[links]]
kind = "blocked-by"
target = "01MAP54SDX6C44D01QXKBF4HNC"

[[acceptance]]
text = "Integers, `f32`, a slice and `&mut` arrive where AAPCS puts them, sp is a multiple of 8, and a small result is extended again. An object built for the other float variant is refused. A float instruction in a C function that a handler without saved float registers calls is Q98003 with its address."
bound = false
+++

Part of: A C function is linked under the same checks as our own code.

Rules: 29.5.2; 41.10a; 24.3.

Red test: conformance/quartzite/Q98003_fp_instruction_without_fpu.

Codes: Q98003.

The attribute Tag_ABI_VFP_args says where floats go. Find float instructions between the mapping symbols $t and $d: 32-bit ones of coprocessor 10 or 11. The written `stack` enters ~QXCES50 (B-094), the written time ~C21BZGM (B-092).
