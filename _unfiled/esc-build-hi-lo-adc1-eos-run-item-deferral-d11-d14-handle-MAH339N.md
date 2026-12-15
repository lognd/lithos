+++
id = "01M9WT1DH0MAH339N5YQNF1KGZ"
title = "ESC build: .hi/.lo, adc1.eos run, item deferral, D11/D14, handle lowering"
type = "task"
category = "in-progress"
priority = "medium"
points = 13
reporter = "logandapp"
created = "2026-12-15T12:15:05Z"
updated = "2026-12-15T12:32:24Z"
idempotency_key = "esc3"

[[acceptance]]
text = "A reading compared by .hi and .lo with a quantity reads as a typed branch; a bare reading as a bool is R25406 side_as_bool"
bound = false

[[acceptance]]
text = "adc1.eos -> run reads as an event run whose period is the trigger route's (front only; mid refuses it as not lowered)"
bound = false
+++
