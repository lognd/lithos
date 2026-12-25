+++
id = "01MAP5X8E8ZJV29246D7AGRR95"
title = "The file of the Cortex-M0+ core states masking, four levels, SysTick and cycles"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:32Z"
updated = "2026-12-25T08:43:32Z"
idempotency_key = "plan-1-0-H-091"
aliases = ["plan H-091"]
labels = ["1.0", "area-h", "creates:packages/lib.arm/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.arm/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WH7EB1FDC707A6RFM58E"

[[links]]
kind = "blocked-by"
target = "01MAP5WSTXH4Z6C9GR2H0316F7"

[[acceptance]]
text = "cortex_m0plus.qzp gives PRIMASK, two priority bits, the vector table with VTOR, SysTick, AIRCR and the cycles of each instruction class with entry and return at both ends; it has no BASEPRI, no fault status registers, no float unit and no divide; the priority registers are marked for word access only."
bound = false
+++

Part of: The RP2040 is described by fact files that the drivers read.

Rules: 16.1b; C-Q7.

Red test: quartzite-front::facts::the_m0plus_core_has_no_threshold.

Arm DDI 0419 (ARMv6-M) and Cortex-M0+ TRM (DDI 0484). The RP2040 has the multiplier of one cycle: an option, so a row of the part. For ~MDM1HB5 (C-131), ~F9YT99M (C-132), ~SFZG5J4 (E-119), ~5STT43X (B-061) and ~76TA0S5 (B-083).
