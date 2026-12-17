+++
id = "01MA1G5GYHNP8SM0VQV5F2BBQ2"
title = "conformance: refusal and accept cases for the scalar const operand (N14-L480)"
type = "task"
category = "in-progress"
priority = "medium"
points = 2
reporter = "logandapp"
created = "2026-12-17T07:58:46Z"
updated = "2026-12-17T08:17:21Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a const of the wrong kind or too wide for its target is refused with R25301 / R25001 at the operand, an accept twin builds"
bound = false

[[acceptance]]
text = "cases run by pwm_cases.rs on the bldc_esc board"
bound = false

[[acceptance]]
text = "no toolchain code change"
bound = false
+++
