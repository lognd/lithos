+++
id = "01MAP5WK2FH4MNH2WQ6GABW7BQ"
title = "The converter rows of the G474 include its clock, its common registers and its start times"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:10Z"
updated = "2026-12-25T08:43:10Z"
idempotency_key = "plan-1-0-H-035"
aliases = ["plan H-035"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "ADC1 to ADC5 and both common blocks have all fields that are driven, with CKMODE and the selector in RCC, SMPR1 and SMPR2 for channels 0 to 18, and the triggers of the injected group; start of the regulator, calibration and conversion have limits; the greatest converter clock of the data sheet stands beside the one that the clock row gives."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b; 12.1.

Red test: quartzite-front::facts::the_converter_clock_is_below_its_limit.

RM0440 chapter 21, DS12288 tables of the ADC. hclk/4 = 42.5 MHz (CKMODE 3) needs no second clock and has no jitter between trigger and sample. The trigger code for tim8.update in grow_node (1) is a guess.
