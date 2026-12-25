+++
id = "01MAP5WVR5RM79WK4SHWM20FGK"
title = "Each pin of the G474 names its edge line, its vector and a mask bit of its own"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:19Z"
updated = "2026-12-25T08:43:19Z"
idempotency_key = "plan-1-0-H-051"
aliases = ["plan H-051"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WHV6VPRRCT9KD4RYCP9X"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[acceptance]]
text = "EXTI lines 0 to 15 and SYSCFG_EXTICR have all registers with access, reset and section; the part file gives for each pin its line, the selector of its port, mask bit, pending bit and vector, and says that lines 5 to 9 and 10 to 15 share one; the gate of SYSCFG is named."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 5.1; 22.2.

Red test: quartzite-front::facts::each_pin_has_one_edge_line.

RM0440 chapters on SYSCFG and EXTI. One line serves the pins with one number on all ports. For ~9N0AEV2 (C-022), ~6KA5388 (C-024), ~G7FSGXV (C-025) and the model ~MQ76SWH (V-034). The block in grow_node has one register.
