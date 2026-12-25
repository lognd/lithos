+++
id = "01MAP52YQM9FQCC6KZVVVS7VSV"
title = "`be16` and `le32` hold bytes in their order and do no arithmetic"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:10Z"
updated = "2026-12-25T08:29:10Z"
idempotency_key = "plan-1-0-N-072"
aliases = ["plan N-072"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/wire.rs", "creates:crates/quartzite/quartzite-mid/tests/layouts.rs"]
scope = ["conformance/quartzite/Q25216_wire_int_order/**", "conformance/lithos/R25210_wire_int_arithmetic/**", "conformance/lithos/R25211_byte_order_store/**", "crates/quartzite/quartzite-front/src/typer/wire.rs", "crates/quartzite/quartzite-mid/tests/layouts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[acceptance]]
text = "0x1234 as `be16` is the bytes 12 34 on every target; `x > y` is Q25216, `x + 1` R25210 and a `le16` stored in a `be16` R25211, each with `.to_native()` as the fix, and the three cases run."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 4.1.

Red test: conformance/quartzite/Q25216_wire_int_order.

Codes: Q25216 R25210 R25211.

`REV16` and `REV` on Thumb, a swap of registers on AVR. One Modbus frame has both orders: its data are high byte first, its checksum low byte first.
