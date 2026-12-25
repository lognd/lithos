+++
id = "01MA2FZDYDVG0HH1JQ8CSTMY1B"
title = "quartzite: I2C speed to TIMINGR from a chip-data table with rise/fall/filter assumptions (N14-L471, Q2)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-17T17:14:40Z"
updated = "2026-12-25T06:42:47Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "changelog.d/**", "docs/using_qz.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "chip-data timingr rows state (kernel clock, speed) -> TIMINGR word plus the rise, fall and filter settings they were computed for"
bound = true

[[acceptance]]
text = "the take checks the row's rise/fall against the board's stated bus rise/fall (Q03517); an unstated rise/fall refuses; a pair not in the table is Q07009; no solver"
bound = true

[[acceptance]]
text = "start_i2c in spec 16.1b via a numbered row; a conformance case per refusal; tests red first"
bound = true
+++
