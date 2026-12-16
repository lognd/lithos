+++
id = "01M9Y5SECM28FR57BFF5Q7MAVE"
title = "F1: PidState layout for a task aggregate"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-16T00:59:41Z"
updated = "2026-12-16T00:59:41Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "docs/spec/**", "changelog.d/**", "examples/bldc_esc/**", "conformance/quartzite/**"]

[[acceptance]]
text = "a PidState aggregate of a task gets a zero bss object per state"
bound = false

[[acceptance]]
text = "an aggregate type with no layout is refused by name"
bound = false
+++
