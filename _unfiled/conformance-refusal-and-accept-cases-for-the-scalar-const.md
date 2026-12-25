+++
id = "01MA1G5GYHNP8SM0VQV5F2BBQ2"
title = "conformance: refusal and accept cases for the scalar const operand (N14-L480)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-17T07:58:46Z"
updated = "2026-12-25T06:42:09Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a const of the wrong kind or too wide for its target is refused with R25301 / R25001 at the operand, an accept twin builds"
bound = true

[[acceptance]]
text = "cases run by pwm_cases.rs on the bldc_esc board"
bound = true

[[acceptance]]
text = "no toolchain code change"
bound = true
+++
