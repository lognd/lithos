+++
id = "01MAP5WXKS8A8VKW11AMTCEPYK"
title = "The DMA channels of the G474 name their requests, their flags and the memory they reach"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:21Z"
updated = "2026-12-25T08:43:21Z"
idempotency_key = "plan-1-0-H-055"
aliases = ["plan H-055"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[acceptance]]
text = "DMA1, DMA2 and DMAMUX have all registers of a channel; the part file has the request number of each data register that is driven and the regions that a controller reaches; a request that the part does not have is Q07009 at the claim."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 16.1b; 19.1.

Red test: quartzite-front::facts::each_data_register_has_a_request_number.

RM0440 chapters on DMA and DMAMUX (table of requests). Every channel of the G4 takes every request. Read whether a controller reaches the CCM SRAM at its second address. quad_fc receives its sticks this way.
