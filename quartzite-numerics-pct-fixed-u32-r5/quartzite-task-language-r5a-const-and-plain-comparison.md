+++
id = "01MA0KF8H58W19VF651Z4T6KT6"
title = "quartzite task language R5a: const and plain comparison operands, return;"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-16T23:37:16Z"
updated = "2026-12-25T06:41:45Z"
scope = ["crates/quartzite/**", "docs/spec/quartzite/**", "conformance/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a named quantity const and a plain integer layout field compare in a task branch"
bound = true

[[acceptance]]
text = "return; ends a task release and builds"
bound = true

[[acceptance]]
text = "unbuilt operand forms are refused by name"
bound = true
+++
