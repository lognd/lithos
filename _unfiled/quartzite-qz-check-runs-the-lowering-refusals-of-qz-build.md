+++
id = "01MA02RCP6FBXS99KWE81Q4QK3"
title = "quartzite: qz check runs the lowering refusals of qz build, all in one pass, and Duty3 names the right group (R1)"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-16T18:45:09Z"
updated = "2026-12-16T19:28:31Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "conformance/lithos/**", "changelog.d/**", "docs/spec/quartzite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "qz check runs the same lowering refusals as qz build (computed duty on a single Pwm, 16-bit shared store, sense chain with no transfer map) and reports every refusal in one pass; qz build accepts exactly what it accepted before"
bound = false

[[acceptance]]
text = "the Duty3 refusal for a single Pwm names the single channel, not a group of 1 channel with Duty3"
bound = false

[[acceptance]]
text = "unit tests written red first, conformance cases where a case exists, decision row if a contract changes, IC-QZ additive with freeze test"
bound = false
+++
