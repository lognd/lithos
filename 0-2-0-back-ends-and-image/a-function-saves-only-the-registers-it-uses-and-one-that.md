+++
id = "01MAP50XBWVGJ21XJFCS35APRW"
title = "A function saves only the registers it uses, and one that needs no stack touches none"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:03Z"
updated = "2026-12-25T08:28:03Z"
idempotency_key = "plan-1-0-B-036"
aliases = ["plan B-036"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/tests/frames.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[acceptance]]
text = "A function of three values has no `push`. In the image of bldc_esc `rt.panic.enter` neither loads from nor stores to the stack in front of its last break store. The frame that the record states for each function is what the image check reads back."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.5.2; 23.5.

Red test: quartzite-native::frames::a_small_function_touches_no_stack.

`PUSH_REGS` in thumb.rs is fixed: r4 to r7 and lr, 20 bytes. A function that never returns saves nothing. sp is a multiple of 8 at each call (AAPCS), so an odd number of saved registers takes a gap. E-131 reads this.
