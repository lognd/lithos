+++
id = "01MAP4ZKCTPT4CDKANN778QGCX"
title = '`out.print("hello, world\n");` sends these bytes out of the port'
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:20Z"
updated = "2026-12-25T08:27:20Z"
idempotency_key = "plan-1-0-E-063"
aliases = ["plan E-063"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "examples/hello/**", "conformance/quartzite/_toolchain/e2e/hello_print/**", "conformance/quartzite/Q43101_handle_op_wrong_typestate__print_on_rx/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZH3J695JZKWH3ET6DZ8W"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHP98MH58MK961B0N23P"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHZ57J8YQ3APFB9QRKZD"

[[acceptance]]
text = "examples/hello holds the program of its gaps file; the interpreter and the emulator see exactly the bytes of expect_tx_bytes.txt in the transmit register; `print` on a `Usart<Rx>` is Q43101 (its stub is full)."
bound = false
+++

Part of: A port, a buffer or a ring is in one place at a time, and text goes out of a port.

Rules: 19.1.

Red test: conformance/quartzite/_toolchain/e2e/hello_print.

Rulings: E-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

The statement and its text are here, queue and handler are area H, numbers in `{ }` area N. The text goes out as its UTF-8 bytes and may be longer than the queue: the task then waits more than once (E-Q6).
