+++
id = "01MA1NCJCG5Z4RAGGADCWBDQ5F"
title = "u32 task state and let, split 1: front type; every computed use refused by name"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-17T09:29:59Z"
updated = "2026-12-17T09:33:49Z"
scope = ["crates/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "state and let accept u32, a copy between them builds with the right bytes"
bound = false

[[acceptance]]
text = "compare, arithmetic, conversion, kernel of a u32 are refused by name, never miscompiled"
bound = false

[[acceptance]]
text = "u32 elsewhere (shared, fixed, units, fn params) stays refused"
bound = false
+++
