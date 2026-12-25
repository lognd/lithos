+++
id = "01MA0BHPCZ3FJ0D4498WFBPH7Q"
title = "quartzite: lower usart take init (baud, frame, tx/rx pins)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T21:18:47Z"
updated = "2026-12-25T06:41:41Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "A usart take with baud, frame, tx_queue and pins lowers to gate, BRR, frame bits and pin AF writes that an emulator test observes"
bound = true

[[acceptance]]
text = "An unreachable baud is refused as Q06101 clock_baud_unreachable naming the achievable bauds"
bound = true

[[acceptance]]
text = "Missing frame is Q07206 decision_uart_frame_missing and missing tx_queue is Q07211 decision_tx_queue_missing"
bound = true

[[acceptance]]
text = "Handle method use and unsupported frames stay refused with a precise message"
bound = true

[[acceptance]]
text = "IC-QZ additions are additive and the freeze test lists them"
bound = true
+++
