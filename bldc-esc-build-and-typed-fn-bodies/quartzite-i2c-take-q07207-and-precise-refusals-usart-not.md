+++
id = "01MA0HR60X48QTX75PHTC5ZHYY"
title = "quartzite: i2c take Q07207 and precise refusals; usart-not-declared message"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T23:07:11Z"
updated = "2026-12-25T06:41:43Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "an i2c take without speed: is Q07207 decision_i2c_speed_missing"
bound = true

[[acceptance]]
text = "every other i2c take form is refused with a precise message that names the form and says the speed-to-timing rule is not defined by the spec"
bound = true

[[acceptance]]
text = "a usart take of a peripheral the part facet does not declare is refused with a precise message, not the generic not-built text"
bound = true

[[acceptance]]
text = "any new frozen types are additive and the freeze test lists them"
bound = true

[[acceptance]]
text = "conformance accept and refuse cases for Q07207 pass"
bound = true
+++
