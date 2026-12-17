+++
id = "01MA0V7308RJ2TD1Z48EWQKVCV"
title = "qz test runner R9b: count executed and not-executed tests, never green for an unrun test"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-17T01:52:37Z"
updated = "2026-12-17T02:05:05Z"
scope = ["crates/quartzite/**", "docs/spec/quartzite/**", "conformance/quartzite/**", "docs/using_qz.md", "docs/spec/DECISIONS.md", "changelog.d/**", "docs/spec/CODES.md", "examples/*/README.md"]

[[acceptance]]
text = "qz test counts executed and not-executed tests separately and a not-executed test is never counted as passed"
bound = false

[[acceptance]]
text = "qz test names each not-executed test on its own line with a registered code and exits non-zero"
bound = false

[[acceptance]]
text = "a skip without assumed is refused as T10101 skip_unwaived and a waived skip is counted as waived, not passed"
bound = false

[[acceptance]]
text = "qz test names each not-executed test on its own line with file, test and reason and exits non-zero"
bound = false
+++
