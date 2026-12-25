+++
id = "01MA0SEHAXK4275WBMGB1FP6Q4"
title = "quartzite task language R5b: .read() on a shared T parameter"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T01:21:44Z"
updated = "2026-12-25T06:41:47Z"
scope = ["crates/quartzite/**", "docs/spec/quartzite/**", "docs/spec/DECISIONS.md", "conformance/quartzite/**", "docs/using_qz.md", "changelog.d/**"]

[[acceptance]]
text = "n.read() on a shared T parameter is a typed value in a task expression, in and out of lock"
bound = true

[[acceptance]]
text = "a task that reads and writes a shared parameter builds"
bound = true

[[acceptance]]
text = "unbuilt shared read forms are refused by name"
bound = true
+++
