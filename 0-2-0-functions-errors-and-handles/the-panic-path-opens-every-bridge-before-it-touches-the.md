+++
id = "01MAP513SBVMRSFZPN111R8MK9"
title = "The panic path opens every bridge before it touches the stack"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:28:10Z"
updated = "2026-12-25T08:28:10Z"
idempotency_key = "plan-1-0-E-131"
aliases = ["plan E-131"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-native/tests/frames.rs", "crates/quartzite/qz/tests/image_selfcheck.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZN3101X68603SZR4V86B"

[[links]]
kind = "blocked-by"
target = "01MAP50XBWVGJ21XJFCS35APRW"

[[acceptance]]
text = "In the image of bldc_esc no instruction of the panic path in front of the last break store loads from the stack or stores to it."
bound = false
+++

Part of: The bridge of the motor is off in a proved time after any fault.

Rules: 23.5.

Red test: qz::image_selfcheck::the_break_stores_of_the_panic_path_come_before_any_stack_use.

Today the path starts with `push {r4-r7, lr}` and moves address and value of the break store through the stack (PUSH_REGS in thumb.rs). CANON K37 (a): the count must not depend on a stack that may have overflowed.
