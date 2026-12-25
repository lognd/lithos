+++
id = "01M9XSRVT8N540R3THVQEHEVT6"
title = "quartzite: build typed fns into the image and lower task-body calls of them (ESC-4a)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T21:29:39Z"
updated = "2026-12-25T06:40:22Z"
scope = ["changelog.d/**", "crates/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/quartzite/**", "examples/bldc_esc/**"]

[[acceptance]]
text = "given a program with typed fns, when the mid lowers it, then each typed fn is one fn.<name> unit in the image and the report no longer lists fn as carried, not lowered"
bound = true

[[acceptance]]
text = "given a task body that calls a built fn with literal arguments, when the mid lowers it, then the call passes the scalars and a result-block pointer and the result fields are readable"
bound = true

[[acceptance]]
text = "given a call whose argument the mid cannot scale exactly, when the mid lowers it, then it is refused at the call by name"
bound = true

[[acceptance]]
text = "given the bldc_esc example, when qz builds it, then the build still stops honestly at the body of task current"
bound = true
+++
