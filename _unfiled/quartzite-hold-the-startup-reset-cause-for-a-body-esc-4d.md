+++
id = "01M9XZACTVQNHVZ1FJPANNFMDM"
title = "quartzite: hold the startup reset cause for a body (ESC-4d)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T23:06:36Z"
updated = "2026-12-25T06:40:29Z"
scope = ["crates/quartzite/**", "docs/spec/**", "conformance/quartzite/**", "examples/bldc_esc/**", "changelog.d/01M9XZACTVQNHVZ1FJPANNFMDM.added.md"]

[[acceptance]]
text = "a &ResetCause parameter bound to the top-level reset cause let is accepted by lower and the report says reset cause: not latched (bound, never read)"
bound = true

[[acceptance]]
text = "a &ResetCause parameter bound to anything but the reset cause let, or a part with no reset cause record, is refused by name"
bound = true

[[acceptance]]
text = "bldc_esc qz build stop moves past cause and is still an honest named refusal"
bound = true
+++
