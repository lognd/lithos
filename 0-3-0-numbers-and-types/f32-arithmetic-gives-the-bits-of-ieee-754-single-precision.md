+++
id = "01MAP52A4Q99A08SCGNR9QTXJR"
title = "`f32` arithmetic gives the bits of IEEE 754 single precision"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:49Z"
updated = "2026-12-25T08:28:49Z"
idempotency_key = "plan-1-0-N-056"
aliases = ["plan N-056"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/quartzite-lir/src/interp.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50H3SQBRJJ06D6X7EW79C"

[[links]]
kind = "blocked-by"
target = "01MAP50JMGEZ0GM4DQMYD909GG"

[[links]]
kind = "blocked-by"
target = "01MAP522BNRVFKDB8YT01ZPFAG"

[[links]]
kind = "blocked-by"
target = "01MAP522YFAFCDHFYXP8ZME682"

[[links]]
kind = "blocked-by"
target = "01MAP5247YYH3N8T5PG1226FH1"

[[links]]
kind = "blocked-by"
target = "01MAP525VXY62K8H7B8T7AQY2N"

[[links]]
kind = "blocked-by"
target = "01MAP526EQ1C4XYWKPPJDK31V0"

[[acceptance]]
text = "100,000 random expressions give in the LIR interpreter and in the emulator the bits of single precision arithmetic on the host, with no fused multiply and add that the source did not write."
bound = false
+++

Part of: `f32` is a number like the others on a part with a floating point unit.

Rules: 9.1.

Red test: quartzite-mid::fnlower::float_bits_equal_the_host.

Rulings: N-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

LIR@1 has the f32 type and operations; thumb.rs refuses every float. The key `fpu: save_in_isr(..)` of `runtime` already exists.
