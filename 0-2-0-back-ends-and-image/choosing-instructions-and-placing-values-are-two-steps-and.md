+++
id = "01MAP50KA9Z2XFGTPZGBQKNCPH"
title = "Choosing instructions and placing values are two steps, and every image keeps its bytes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:27:53Z"
updated = "2026-12-25T08:27:53Z"
idempotency_key = "plan-1-0-B-031"
aliases = ["plan B-031"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-native/src/place.rs", "creates:crates/quartzite/quartzite-native/tests/place.rs"]
scope = ["crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-native/src/lib.rs", "crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-native/src/place.rs", "crates/quartzite/quartzite-native/tests/place.rs"]

[[acceptance]]
text = "The back end first makes a list of instructions over named values, each with what it reads and writes, then gives each value its place. The stack slots of today are the first way to place them, and the images of all examples and cases are byte for byte those of before."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.1; 29.5.2.

Red test: quartzite-native::place::the_slots_of_today_give_the_same_bytes.

`FnGen` writes instructions over r0 to r3 at once. Cut a 64-bit value into two values here (on AVR one for each byte), so that the placer sees single registers; calls and fixed registers are limits on an operand. All back ends use the two steps.
