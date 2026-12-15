+++
id = "01M9XKQ6K0MGAAA7GN98BBB3TS"
title = "quartzite: lower shared items (storage, Latest binding check), step ESC-3"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-15T19:43:53Z"
updated = "2026-12-15T20:54:44Z"
scope = ["changelog.d/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/tests/items.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/tests/handles.rs", "crates/quartzite/quartzite-mid/src/**", "crates/quartzite/quartzite-mid/tests/**", "crates/quartzite/qz/tests/examples.rs", "docs/spec/DECISIONS.md", "docs/spec/quartzite/05_build_policy_and_semantics/**", "docs/spec/quartzite/cards/**", "conformance/quartzite/**"]

[[acceptance]]
text = "given a shared item with an evaluated value, when the front reads it, then the item keeps its value and is not deferred"
bound = false

[[acceptance]]
text = "given a shared item of a type no wider than atomic_width, when the mid lowers a program, then the object is one aligned item in the rt.shared unit, bss when zero, and the report names it and its writers"
bound = false

[[acceptance]]
text = "given a shared item wider than atomic_width, when the mid lowers a program, then it is refused at its line citing the masked-region decision"
bound = false

[[acceptance]]
text = "given a Latest parameter bound to a shared of another type, when the front resolves the run, then R25301 kind_mismatch"
bound = false

[[acceptance]]
text = "given the bldc_esc example, when qz builds it, then the build advances past shared and stops honestly at the next unbuilt item"
bound = false
+++
