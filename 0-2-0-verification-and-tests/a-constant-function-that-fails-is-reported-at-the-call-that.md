+++
id = "01MAP50YX59ZZHSY2753YS32HC"
title = "A constant function that fails is reported at the call that asked for it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:05Z"
updated = "2026-12-25T08:28:05Z"
idempotency_key = "plan-1-0-V-078"
aliases = ["plan V-078"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/items/fneval.rs", "crates/quartzite/quartzite-front/src/items/constval.rs", "conformance/quartzite/Q26203_const_fn_error/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50VP1GYH49NHSGD1ZK3VT"

[[acceptance]]
text = "`const k: V<fixed<i16, 11>> = gain(0A);` with a division by its argument is Q26203 at the call, and a note names line and operation inside `gain`. The same function with 2A gives the constant."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4; 15.1.

Red test: conformance/quartzite/Q26203_const_fn_error.

Codes: Q26203.

The full case of today is about a filter in the z domain and leaves with that section; take the gains of examples/bldc_esc for the new one. The fuel limit is Q26205 and belongs to area E.
