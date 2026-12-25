+++
id = "01MAP4ZEKF75F4Y1S4MQXCES50"
title = "A program whose stack can overflow is refused with the path that needs the most"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:15Z"
updated = "2026-12-25T08:27:15Z"
idempotency_key = "plan-1-0-B-094"
aliases = ["plan B-094"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emit/src/stack.rs"]
scope = ["crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/quartzite-mid/src/types.rs", "conformance/quartzite/Q98001_stack_bound_exceeded/**", "crates/quartzite/quartzite-emit/tests/stage9.rs", "crates/quartzite/quartzite-emit/src/stack.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[acceptance]]
text = "The build gives for each level the deepest path with its functions and bytes, and the sum over all levels with one exception frame each. bldc_esc with a stack of 256 bytes is Q98001 at the word `stack` with both numbers and the path; both sides of the case pass."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 24.3.

Red test: conformance/quartzite/Q98001_stack_bound_exceeded.

Codes: Q98001.

AN4 gives the frame of each function, and calls have no cycle (LV4). An exception costs 32 bytes and up to 4 for alignment, 104 where floats run below it. Tasks of one level share one term. Test: no example goes deeper in the emulator.
