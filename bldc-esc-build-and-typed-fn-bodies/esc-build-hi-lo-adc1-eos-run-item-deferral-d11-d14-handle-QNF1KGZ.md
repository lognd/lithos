+++
id = "01M9WT1DH0MAH339N5YQNF1KGZ"
title = "ESC build: .hi/.lo, adc1.eos run, item deferral, D11/D14, handle lowering"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 13
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T12:15:05Z"
updated = "2026-12-25T06:39:44Z"
idempotency_key = "esc3"
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/duty.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/tests/handles.rs", "crates/quartzite/quartzite-front/tests/pwm.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/qz/tests/examples.rs", "examples/bldc_esc/firmware/esc.qz"]

[[acceptance]]
text = "A reading compared by .hi and .lo with a quantity reads as a typed branch; a bare reading as a bool is R25406 side_as_bool"
bound = true

[[acceptance]]
text = "adc1.eos -> run reads as an event run whose period is the trigger route's (front only; mid refuses it as not lowered)"
bound = true
+++
