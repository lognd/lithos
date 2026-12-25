+++
id = "01MAP5WQ76303H0DCQ5VTSJ6Y1"
title = "The part file states how long a fault, a break and a reset take to reach the pins, and what a debugger stops"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:14Z"
updated = "2026-12-25T08:43:14Z"
idempotency_key = "plan-1-0-H-038"
aliases = ["plan H-038"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**", "creates:packages/lib.arm/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**", "packages/lib.arm/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WPXED1GBKR1YAFR3XM4Z"

[[acceptance]]
text = "`exception.entry.hi`, `break.latency.hi`, the delays of reset pin and brown-out and the independent clock of the watchdog are rows with their places; the bits of DBGMCU that hold watchdog and timers while a debugger holds the core are a named sequence; the report of bldc_esc prints the times."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 23.5; 16.2.

Red test: quartzite-front::facts::the_break_latency_is_a_row_of_the_manual.

For ~N1P73EB (E-132), ~P4RM188 (U-098) and ~MJY3BTQ (B-112). DS12288 (NRST, BOR), RM0440 chapter on TIM1 (break input, filter, MOE) and on DBGMCU. Where the maker gives a typical value only, the row is `typical` and what rests on it is assumed.
