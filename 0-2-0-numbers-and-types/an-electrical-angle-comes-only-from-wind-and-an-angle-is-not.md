+++
id = "01MAP51MP0V71X0W6W9XCPWKC4"
title = "An electrical angle comes only from `wind`, and an angle is not scaled or added to an angle"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:27Z"
updated = "2026-12-25T08:28:27Z"
idempotency_key = "plan-1-0-N-049"
aliases = ["plan N-049"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "examples/bldc_esc/firmware/esc.qz", "examples/bldc_esc/firmware/prelude.qz", "conformance/quartzite/Q25204_angle_electrical_as_mechanical/**", "conformance/quartzite/Q25702_group_add_group/**", "conformance/quartzite/Q25703_group_times_scalar/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[acceptance]]
text = "bldc_esc types its transforms with `rot2<electrical>` and keeps its bytes; the encoder reading given to `clarke_park` and `theta` given where the encoder angle is wanted are Q25204, `theta + theta` is Q25702, and `theta * 7` is Q25703 with `theta.wind(7)` as the fix."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: 7.1; 14.3.

Red test: conformance/quartzite/Q25204_angle_electrical_as_mechanical.

Codes: Q25204 Q25702 Q25703.

`rot2<u16>` is the only angle type today, so a forgotten `.wind(pole_pairs)` is not found. The text of Q25204 has one direction (electrical where mechanical is wanted): build both.
