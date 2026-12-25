+++
id = "01MAP506WTJRS4Y1K6M8YGGZEJ"
title = "A branch reaches every block of its function"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:40Z"
updated = "2026-12-25T08:27:40Z"
idempotency_key = "plan-1-0-B-022"
aliases = ["plan B-022"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/tests/reach.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-rt/src/lib.rs", "crates/quartzite/quartzite-native/tests/reach.rs"]

[[acceptance]]
text = "A function of 40 KB with a conditional branch over 30 KB is encoded and runs. A branch takes 2 bytes where that reaches and 4 where it does not, and no example grows by it."
bound = false
+++

Part of: Every operation of the first programs has its instruction on Thumb.

Rules: 29.5.2; 29.5.7.

Red test: quartzite-native::reach::a_branch_over_30_kilobytes_arrives.

Today `b_cond` reaches 256 bytes and `b` 2 KB, a longer one is refused, and rt/units.rs and quartzite-rt order their blocks around that. Start with short branches and lengthen until nothing changes: lengths only grow, so it ends. Pools move too.
