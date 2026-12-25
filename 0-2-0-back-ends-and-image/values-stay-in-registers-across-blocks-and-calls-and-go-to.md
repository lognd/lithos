+++
id = "01MAP50MDS21025A0CWXPGRMAY"
title = "Values stay in registers across blocks and calls and go to the stack only when registers run out"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:27:54Z"
updated = "2026-12-25T08:27:54Z"
idempotency_key = "plan-1-0-B-033"
aliases = ["plan B-033"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/place.rs"]
scope = ["crates/quartzite/quartzite-native/src/lib.rs", "crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-native/tests/frames.rs", "crates/quartzite/quartzite-native/src/place.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVWTWQ9QYWSNVYP26FMV"

[[links]]
kind = "blocked-by"
target = "01MAP50KVQKQJYYVWFRJW6QZNG"

[[acceptance]]
text = "At most one in ten instructions of `current` in bldc_esc is a load or store of a stack slot (today one in two). 10,000 random functions with up to 40 values alive agree with the interpreter, one with 300 alive builds, and `br` with arguments and jumps with more than eight are built."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.1; 29.5.2.

Red test: quartzite-native::place::the_motor_loop_leaves_the_stack.

Linear scan over live intervals in block order. r4 to r11 hold values over a call, r0 to r3 and r12 the others. Moves at the end of a block are one parallel copy. Counted: `current` has at most 14 words alive, so it needs hardly a slot.
