+++
id = "01M9X48W0BJ005SY1PJ7723AJF"
title = "quartzite: Sensor handle parameters lower in a task body (D1)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T15:13:55Z"
updated = "2026-12-25T06:39:55Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "a comparison of .hi or .lo with a constant lowers to counts against the exact crossing count"
bound = true

[[acceptance]]
text = "the counts are the result register's field, loaded once at the reading"
bound = true

[[acceptance]]
text = "a carry lacking a transfer field is refused as not built, naming sense_chain.<chain>.<field>"
bound = true

[[acceptance]]
text = "the regen task of the ESC builds in a cut-down copy"
bound = true
+++
