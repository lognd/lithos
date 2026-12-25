+++
id = "01MAP4ZH3J695JZKWH3ET6DZ8W"
title = "`let (tx, rx) = uart.split();` gives two handles and ends `uart`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:18Z"
updated = "2026-12-25T08:27:18Z"
idempotency_key = "plan-1-0-E-062"
aliases = ["plan E-062"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/tests/usart.rs", "conformance/quartzite/Q43005_linear_value_used_twice__uart_used_after_split/**", "conformance/quartzite/_pending/HELLO_T0_not_built.md"]

[[acceptance]]
text = "`tx` and `rx` pass to a task as `Usart<Tx>` and `Usart<Rx>`; a later use of `uart` is Q43005 and names the split (its stub is full); a `let` with three names and a split of a timer are refused at their place with exit 1."
bound = false
+++

Part of: A port, a buffer or a ring is in one place at a time, and text goes out of a port.

Rules: 19.1.

Red test: conformance/quartzite/Q43005_linear_value_used_twice__uart_used_after_split.

At the top level a handle that is split or given another name is gone from its old name. Take the rows that this answers out of HELLO_T0_not_built.md. A handle that nobody uses is no leak at the top level (19.1a).
