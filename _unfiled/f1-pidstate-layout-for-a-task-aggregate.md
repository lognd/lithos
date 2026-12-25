+++
id = "01M9Y5SECM28FR57BFF5Q7MAVE"
title = "F1: PidState layout for a task aggregate"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T00:59:41Z"
updated = "2026-12-25T06:40:42Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "changelog.d/**", "examples/bldc_esc/**", "conformance/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/04_regolith/4_12_std_control.md"]

[[acceptance]]
text = "a PidState aggregate of a task gets a zero bss object per state"
bound = true

[[acceptance]]
text = "an aggregate type with no layout is refused by name"
bound = true
+++
