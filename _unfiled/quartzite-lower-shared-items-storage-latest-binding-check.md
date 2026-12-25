+++
id = "01M9XKQ6K0MGAAA7GN98BBB3TS"
title = "quartzite: lower shared items (storage, Latest binding check), step ESC-3"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T19:43:53Z"
updated = "2026-12-25T06:40:18Z"
scope = ["changelog.d/**", "crates/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/quartzite/**"]

[[acceptance]]
text = "given a shared item with an evaluated value, when the front reads it, then the item keeps its value and is not deferred"
bound = true

[[acceptance]]
text = "given a shared item of a type no wider than atomic_width, when the mid lowers a program, then the object is one aligned item in the rt.shared unit, bss when zero, and the report names it and its writers"
bound = true

[[acceptance]]
text = "given a shared item wider than atomic_width, when the mid lowers a program, then it is refused at its line citing the masked-region decision"
bound = true

[[acceptance]]
text = "given a Latest parameter bound to a shared of another type, when the front resolves the run, then R25301 kind_mismatch"
bound = true

[[acceptance]]
text = "given the bldc_esc example, when qz builds it, then the build advances past shared and stops honestly at the next unbuilt item"
bound = true
+++
