+++
id = "01M9Y1FJ87VH41V5ARZ5HZX424"
title = "quartzite: call a built fn with reading, angle and result-field arguments (ESC-4e)"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T23:44:23Z"
updated = "2026-12-25T08:31:22Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/**", "examples/bldc_esc/**", "changelog.d/**"]

[[acceptance]]
text = "a reading passed to a built fn is converted exactly to the parameter scale, rounded half to even and saturated at the parameter range"
bound = false

[[acceptance]]
text = "a held angle passes as an angle parameter"
bound = false

[[acceptance]]
text = "a field of a call result is read back from the result block and passed on at its scale"
bound = false

[[acceptance]]
text = "an argument whose scale or interval does not fit the parameter is refused by name"
bound = false
+++
