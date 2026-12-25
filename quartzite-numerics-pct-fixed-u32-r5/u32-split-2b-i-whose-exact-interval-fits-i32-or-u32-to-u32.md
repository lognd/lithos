+++
id = "01MA1SE40E4QNNCTDVKVZMYZ8F"
title = "u32 split 2b-i: + - * whose exact interval fits i32 or u32; .to(u32/i32) queued"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T10:40:45Z"
updated = "2026-12-25T06:42:20Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a product or sum whose exact interval fits u32 builds and compares unsigned"
bound = true

[[acceptance]]
text = "a result whose interval exceeds i32 and u32 stays refused by name"
bound = true

[[acceptance]]
text = "conformance accept/refuse case and using_qz line; N14-L486"
bound = true
+++
