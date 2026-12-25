+++
id = "01MA0XTR06R5C30T44WWHRGMGC"
title = "qz R11: unchecked-claims line for require/progress/variant, names read against program and board"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-17T02:38:18Z"
updated = "2026-12-25T06:41:50Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "docs/using_qz.md", "examples/*/README.md", "changelog.d/**"]

[[acceptance]]
text = "qz check and qz build print one stderr line beginning 'unchecked claims:' counting the require, progress and variant claims read and not proved, and the names they observe that resolve to nothing in the program or the board; the exit code is unchanged"
bound = true

[[acceptance]]
text = "the line is absent for a program with no claim and the names a claim observes are listed when they resolve to nothing"
bound = true
+++
