+++
id = "01MA3SBJZ1HBG1BSR1MBJF9MDC"
title = "C6: bind NMI and HardFault vector words to a fail-closed trap"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-18T05:17:50Z"
updated = "2026-12-25T06:43:48Z"
scope = ["conformance/quartzite/_fixtures/differential/esc_noclaims/golden.txt", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/qz/tests/differential.rs", "crates/quartzite/qz/tests/examples.rs", "crates/quartzite/qz/tests/source.rs"]

[[acceptance]]
text = "Given a built Thumb example image, when its vector words 2 and 3 are read, then both are non-zero, carry the Thumb bit and point into an executable segment"
bound = true
+++
