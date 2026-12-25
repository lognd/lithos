+++
id = "01MAP5WPXED1GBKR1YAFR3XM4Z"
title = "The advanced timers of the G474 have rows for dead time, break input and repetition from the manual"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:14Z"
updated = "2026-12-25T08:43:14Z"
idempotency_key = "plan-1-0-H-039"
aliases = ["plan H-039"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WMKYQKVBAQN71Y3MN549"

[[acceptance]]
text = "TIM1 and TIM8 have all fields of CR1, CR2, SMCR, DIER, SR, EGR, CCMR1, CCMR2, CCER, RCR, BDTR and AF1 with reset values and sections; the dead-time table gives 95 to 105 ns as a code and a time at both ends of the clock band; the outputs of bldc_esc keep their register writes, or each change is explained."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b; 5.1a.

Red test: quartzite-front::facts::the_dead_time_table_is_that_of_the_manual.

RM0440 chapter on TIM1 and TIM8: every row of the fixture is from memory. OSSI, OSSR and LOCK decide what a pin does while MOE is 0. ~Y85ZHVG (V-021) and ~N4FBKSY (V-022) model these registers from the same paragraphs, by another worker.
