+++
id = "01MAP5114EEM4KTXN5SNZ851Y8"
title = "The converter takes its sample at the instant that its trigger names"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:07Z"
updated = "2026-12-25T08:28:07Z"
idempotency_key = "plan-1-0-V-023"
aliases = ["plan V-023"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/adc.rs", "creates:crates/quartzite/quartzite-world/tests/adc.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/adc.rs", "crates/quartzite/quartzite-world/tests/adc.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP50V3NTRPA7NQY1Y85ZHVG"

[[acceptance]]
text = "adc1 starts at tim1.update, holds its input 0.5 us later and raises `eos` after both ranks. A current that steps inside the sampling window changes the reading, one that steps after it does not."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 5.1a; 12.2.

Red test: quartzite-world::adc::a_step_after_the_hold_instant_is_not_seen.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The injected group has its own result registers and flag. A wrong EXTSEL code must give no conversion at all, so take the trigger table from the manual and not from the driver.
