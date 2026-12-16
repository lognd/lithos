+++
id = "01MA0BHPCZ3FJ0D4498WFBPH7Q"
title = "quartzite: lower usart take init (baud, frame, tx/rx pins)"
type = "task"
category = "todo"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-16T21:18:47Z"
updated = "2026-12-16T21:18:51Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "docs/spec/DECISIONS.md", "changelog.d/**"]

[[acceptance]]
text = "A usart take with baud, frame, tx_queue and pins lowers to gate, BRR, frame bits and pin AF writes that an emulator test observes"
bound = false

[[acceptance]]
text = "An unreachable baud is refused as Q06101 clock_baud_unreachable naming the achievable bauds"
bound = false

[[acceptance]]
text = "Missing frame is Q07206 decision_uart_frame_missing and missing tx_queue is Q07211 decision_tx_queue_missing"
bound = false

[[acceptance]]
text = "Handle method use and unsupported frames stay refused with a precise message"
bound = false

[[acceptance]]
text = "IC-QZ additions are additive and the freeze test lists them"
bound = false
+++
