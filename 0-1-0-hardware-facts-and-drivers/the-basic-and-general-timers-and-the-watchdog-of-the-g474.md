+++
id = "01MAP5WMKYQKVBAQN71Y3MN549"
title = "The basic and general timers and the watchdog of the G474 have rows from the manual"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:12Z"
updated = "2026-12-25T08:43:12Z"
idempotency_key = "plan-1-0-H-033"
aliases = ["plan H-033"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "TIM2 to TIM7 and IWDG have all fields of each register that is driven, with reset values and sections, for edge and centre counting, compare channels 1 to 4 and the encoder; the band of the LSI and the update times of the watchdog are limits; fade and blinky keep their register writes, or each change is explained."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b.

Red test: quartzite-front::facts::the_general_timers_have_four_channels.

RM0440 chapters on TIM2 to TIM5, TIM6 and TIM7, IWDG. In the fixture TIM2 is one register and TIM3 the encoder only; fade has its own tim_gp32. The limit of 42 ms for an update of the watchdog is below five periods of the slowest LSI (43.4 ms).
