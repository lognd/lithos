+++
id = "01MAP5X64JBX680T0X8MNST3TZ"
title = "A layout value with a missing, repeated or unknown field is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:30Z"
updated = "2026-12-25T08:43:30Z"
idempotency_key = "plan-1-0-H-133"
aliases = ["plan H-133"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/fnbody.rs", "conformance/quartzite/Q25522*/**", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5201SDDB0S9N2S3VXJA8M"

[[acceptance]]
text = "`Duty3(a: x, b: y)` is Q25522 and names `c`; `Duty3(a: x, a: y, b: z, c: w)` names the second `a`; `Duty3(a: x, b: y, d: z)` names `d` and the fields there are; the same three mistakes in a layout of the program give the same code; the case runs on both sides."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 5.1a; N-Q5.

Red test: conformance/quartzite/Q25522_duty3_field_invalid.

Codes: Q25522.

Ruling N-Q5 gives this code to every layout value. fnbody.rs builds Duty3 and DqRef by hand and takes fields in any number. Do it in the one typer and not in the reader of one type.
