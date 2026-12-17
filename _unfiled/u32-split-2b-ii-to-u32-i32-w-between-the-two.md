+++
id = "01MA1V4D7S7GBBYJBMV6MF15HN"
title = "u32 split 2b-ii: .to(u32|i32, w) between the two"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-17T11:10:23Z"
updated = "2026-12-17T11:24:43Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = ".to(u32, w) of an i32 and .to(i32, w) of a u32 build for wrap sat check trap"
bound = false

[[acceptance]]
text = "anything else on a u32 conversion stays refused by name"
bound = false

[[acceptance]]
text = "conformance case, using_qz line, N14-L487"
bound = false
+++
