+++
id = "01M9Y3E3XXG5584YSP766SZF8H"
title = "quartzite: a reading and a held angle as arguments of a built fn call"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-16T00:18:32Z"
updated = "2026-12-25T06:40:37Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/**", "examples/bldc_esc/**"]

[[acceptance]]
text = "a held angle is accepted as an angle parameter of a built fn call"
bound = true

[[acceptance]]
text = "a reading argument is converted exactly to the parameter scale, rounded half to even and saturated at the parameter range"
bound = true

[[acceptance]]
text = "a reading whose conversion needs more than one word, or a unit that differs from the parameter, is refused by name"
bound = true
+++
