+++
id = "01MA1QGNHEH5V29QBJZJJJ9N56"
title = "u32 split 2a: unsigned compare of u32 (front CmpU, mid Ult/Ule); arithmetic queued"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T10:07:11Z"
updated = "2026-12-25T06:42:18Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a compare of u32 values is unsigned end to end (state, let, literal), proven by running the LIR"
bound = true

[[acceptance]]
text = "a compare mixing a negative signed value with a u32 is refused by name"
bound = true

[[acceptance]]
text = "R25001 conformance cases on u32 and a using_qz line; N14-L485 closes N14-L484"
bound = true
+++
