+++
id = "01MAP4YZF1V7CWWHDCFMKQXVMN"
title = "A driver of the library can own a vector, and its handler is a context with a row"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:00Z"
updated = "2026-12-25T08:27:00Z"
idempotency_key = "plan-1-0-C-021"
aliases = ["plan C-021"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "examples/hello/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[acceptance]]
text = "In hello the vector of usart1 enters the transmit handler of the driver. The context list names it with its source, its level, its owner `usart1` and a least spacing of one byte time (86.8 us at 115,200 baud, 8N1)."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 19.1; 20.2.

Red test: quartzite-mid::graph.rs::a_driver_handler_is_a_context_with_its_vector_and_spacing.

The driver gives body, source, flag and spacing; this ticket puts them into graph, levels and vector table (`plan` in rt/units.rs). SPI, I2C, ADC and CAN drivers follow this shape, so write it down in the module text.
