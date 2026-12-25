+++
id = "01MAP536QDRQD1MAN92K65HFRZ"
title = "`x[7:4]` takes bits of an integer and `a ++ b` joins two, each with its exact width"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:18Z"
updated = "2026-12-25T08:29:18Z"
idempotency_key = "plan-1-0-N-037"
aliases = ["plan N-037"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/bits.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "conformance/quartzite/Q25707_slice_notation_wrong/**", "crates/quartzite/quartzite-front/src/typer/bits.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[links]]
kind = "blocked-by"
target = "01MAP51XB41K4HZEVJ8VG65P13"

[[acceptance]]
text = "`raw[15:4]` of a `u16` is a `u12`, `hi ++ lo` of two `u8` is a `u16`, `x[3]` is a `bool`; `x[0..4]` on an integer and `a[3:0]` on an array are Q25707 with the right form as the fix."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 4.1.

Red test: conformance/quartzite/Q25707_slice_notation_wrong.

Codes: Q25707.

Lower to shift and mask. Bit 0 is the lowest; the high end stands first.
