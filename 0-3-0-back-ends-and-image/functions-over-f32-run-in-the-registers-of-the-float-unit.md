+++
id = "01MAP5247YYH3N8T5PG1226FH1"
title = "Functions over `f32` run in the registers of the float unit"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:43Z"
updated = "2026-12-25T08:28:43Z"
idempotency_key = "plan-1-0-B-046"
aliases = ["plan B-046"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-native/src/place.rs", "creates:crates/quartzite/quartzite-native/tests/float.rs"]
scope = ["crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-native/src/place.rs", "crates/quartzite/quartzite-native/tests/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[links]]
kind = "blocked-by"
target = "01MAP522YFAFCDHFYXP8ZME682"

[[acceptance]]
text = "10,000 random functions with integers and `f32` agree with the interpreter; a function of four `f32` parameters takes them in s0 to s3, and values that live over a call stay in s16 to s31. `x * k + y` is a product and a sum, never one fused instruction."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 29.5.1; 9.1.

Red test: quartzite-native::float::random_float_functions_agree.

A second class of registers for the placer; the walk of ~JW6QZNG (B-032) covers it. Arguments as in the hard float variant of AAPCS, so that a C object fits (B-123). A constant comes from the pool. N-056 lowers into this.
