+++
id = "01M9XZACTVQNHVZ1FJPANNFMDM"
title = "quartzite: hold the startup reset cause for a body (ESC-4d)"
type = "task"
category = "in-progress"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-15T23:06:36Z"
updated = "2026-12-15T23:06:41Z"
scope = ["crates/quartzite/**", "docs/spec/**", "conformance/quartzite/**", "examples/bldc_esc/**", "changelog.d/01M9XZACTVQNHVZ1FJPANNFMDM.added.md"]

[[acceptance]]
text = "a &ResetCause parameter bound to the top-level reset cause let is accepted by lower and the report says reset cause: not latched (bound, never read)"
bound = false

[[acceptance]]
text = "a &ResetCause parameter bound to anything but the reset cause let, or a part with no reset cause record, is refused by name"
bound = false

[[acceptance]]
text = "bldc_esc qz build stop moves past cause and is still an honest named refusal"
bound = false
+++
