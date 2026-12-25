+++
id = "01MA1D1DN4A4RRH3JP7H9HF8RM"
title = "R5 scalar const as a task-body operand (int, fixed, bool)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T07:04:05Z"
updated = "2026-12-25T06:42:04Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a dimensionless int or fixed const, and a bool const, read as an operand of a task-body write, let, state init, call argument and arithmetic"
bound = true

[[acceptance]]
text = "an unknown name, a quantity const and a non power-of-two scale stay refused by name"
bound = true

[[acceptance]]
text = "no IC-QZ type added; all gates and the five examples unchanged"
bound = true
+++
