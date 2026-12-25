+++
id = "01MA07C464DW6BSP74DZB9CRZX"
title = "quartzite: qz check and qz test name-check test files against the design (R9 first half, T3)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-16T20:05:50Z"
updated = "2026-12-25T06:41:35Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "docs/using_qz.md", "docs/spec/DECISIONS.md", "examples/apogee_fc/**", "examples/grow_node/**", "examples/quad_fc/**", "examples/bldc_esc/**"]

[[acceptance]]
text = "A test file under firmware/tests/ naming an unknown task, shared param, port, bench net or expect name is refused by qz check with a registered code and the name and line"
bound = true

[[acceptance]]
text = "qz test runs the same name checks before its not built exit 3"
bound = true

[[acceptance]]
text = "conformance accept and refuse cases cover the name checks"
bound = true

[[acceptance]]
text = "all CI gates pass on the final head"
bound = true
+++
