+++
id = "01MAP5WECRGRM1WTHZGHH5CWW9"
title = "One record gives for each driver its claim keys, start steps, sources, operations and longest times"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:05Z"
updated = "2026-12-25T08:43:05Z"
idempotency_key = "plan-1-0-H-101"
aliases = ["plan H-101"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/drivers.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/src/drivers.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[acceptance]]
text = "The record of the USART lists the keys `baud`, `frame`, `tx_queue`, its start sequence, the source of its transmit interrupt with vector, flag, enable bit and least spacing, and the operation `print` with its longest chip time; the claims of today read their keys from it, the examples keep their bytes, and a freeze test prints the record."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 5.1a; 16.1b; 19.1; F-Q13.

Red test: quartzite-front::freeze::the_driver_record_has_one_shape.

Here C (~MKQXVMN (C-021), ~1B0N23P (C-043), ~7J9WGHE (C-083)), F (~WKS1SCM (F-093), ~3851P82 (F-122)), N (~48R6AEY (N-010): a handle is read or written by one operation of this record) and V meet: agree on the shape, later only rows are added. Each reader in items/*.rs has its own list of keys today.
