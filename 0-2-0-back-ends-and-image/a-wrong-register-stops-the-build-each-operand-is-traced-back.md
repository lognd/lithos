+++
id = "01MAP50KVQKQJYYVWFRJW6QZNG"
title = "A wrong register stops the build: each operand is traced back to the value it should hold"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:27:54Z"
updated = "2026-12-25T08:27:54Z"
idempotency_key = "plan-1-0-B-032"
aliases = ["plan B-032"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/trace.rs", "creates:crates/quartzite/quartzite-native/tests/trace.rs"]
scope = ["crates/quartzite/quartzite-native/src/lib.rs", "crates/quartzite/quartzite-native/src/trace.rs", "crates/quartzite/quartzite-native/tests/trace.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50KA9Z2XFGTPZGBQKNCPH"

[[acceptance]]
text = "After placement a forward walk keeps for every register and stack slot the set of values that it holds, cut down where paths join. An operand that does not hold its value stops the build as a defect of the tool with function, instruction and both values; 20 planted faults are all found."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.5.2; 39.2.

Red test: quartzite-native::trace::twenty_planted_faults_are_found.

Method: Rideau and Leroy, Validating register allocation and spilling, 2010. It runs in every build. Plant: a lost spill, moves in the wrong order, a cycle of moves, a register that a call destroys, a wrong slot, the value of the other arm.
