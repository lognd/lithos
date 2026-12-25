+++
id = "01MAP5201SDDB0S9N2S3VXJA8M"
title = "A layout value is built, copied, compared and passed in a body"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:39Z"
updated = "2026-12-25T08:28:39Z"
idempotency_key = "plan-1-0-N-073"
aliases = ["plan N-073"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-mid/tests/layouts.rs"]
scope = ["crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/src/body/call.rs", "crates/quartzite/quartzite-mid/src/body/latest.rs", "crates/quartzite/quartzite-mid/tests/layouts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51XX5J3S1MB5TNVCJWKGD"

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[links]]
kind = "blocked-by"
target = "01MAP51Z5X82673NEMCDTFXK2V"

[[acceptance]]
text = "`let s = Setpoint(id: 0A, iq: 2A); r.write(s);` and a function that takes and returns a layout of 12 bytes build; `a == b` compares fields and never the padding."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 4.1; 21.1.

Red test: quartzite-mid::layouts::a_layout_travels_whole.

A write of a layout is not read today, and `shared` refuses 48 and 64 bits (N14-Q248). quad_fc needs three axes of 16 bits in one snapshot. A missing or repeated field has no code yet (N-Q5).
