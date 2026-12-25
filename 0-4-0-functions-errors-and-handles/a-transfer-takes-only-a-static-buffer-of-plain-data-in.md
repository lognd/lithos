+++
id = "01MAP54077X9GR0PWXYPCFK9VK"
title = "A transfer takes only a static buffer of plain data in memory that its channel reaches"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53ZS1ZK01ZF76WCW0ZMRP"
reporter = "logandapp"
created = "2026-12-25T08:29:44Z"
updated = "2026-12-25T08:46:04Z"
idempotency_key = "plan-1-0-E-066"
aliases = ["plan E-066"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q43201*/**", "conformance/quartzite/Q43202*/**", "conformance/quartzite/Q43204*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP5WXKS8A8VKW11AMTCEPYK"

[[links]]
kind = "blocked-by"
target = "01MAP5XAMAW46WYE76895AM0ZC"

[[acceptance]]
text = "`ch.start(to: buf, ..)` is Q43204 when the call passes a `var` of a task, Q43201 for an array of `bool`, and Q43202 for a static in a region that the channel does not reach, with one that fits as the edit; the three cases are full."
bound = false
+++

Part of: A port, a buffer or a ring is in one place at a time, and text goes out of a port.

Rules: 19.1; 19.1a.

Red test: conformance/quartzite/Q43204_dma_buffer_in_stack_frame.

Codes: Q43201 Q43202 Q43204.

19.1a passes the buffer as `buf: &mut [64]u8`: follow the parameter to the item at each call. Q43013 is the same rule as Q43202 and is retired. pico_adc needs it first.
