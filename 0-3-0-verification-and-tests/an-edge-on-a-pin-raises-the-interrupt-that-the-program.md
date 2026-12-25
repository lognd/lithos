+++
id = "01MAP52MY4AS218N2F5MQ76SWH"
title = "An edge on a pin raises the interrupt that the program routed it to"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:00Z"
updated = "2026-12-25T08:45:51Z"
idempotency_key = "plan-1-0-V-034"
aliases = ["plan V-034"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/exti.rs", "creates:crates/quartzite/quartzite-world/tests/exti.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/exti.rs", "crates/quartzite/quartzite-world/tests/exti.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP5WVR5RM79WK4SHWM20FGK"

[[links]]
kind = "blocked-by"
target = "01MAP5WZF7N94Y8FTP7Z7SVEDT"

[[acceptance]]
text = "A rising edge on PC4 reaches the handler for `imu_int` of quad_fc, an edge on PA4 does not. Two edges while the pending bit is set are one interrupt, and an edge that comes while the line is masked stays pending."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 22.2; 22.3.

Red test: quartzite-world::exti::two_edges_while_pending_are_one_interrupt.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The choice of the port sits in SYSCFG, not in EXTI, and its clock gate is easy to forget: without the clock the write has no effect. Pending bits are cleared by writing 1.
