+++
id = "01MA1NCJCG5Z4RAGGADCWBDQ5F"
title = "u32 task state and let, split 1: front type; every computed use refused by name"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T09:29:59Z"
updated = "2026-12-25T06:42:15Z"
scope = ["crates/quartzite/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "state and let accept u32, a copy between them builds with the right bytes"
bound = true

[[acceptance]]
text = "compare, arithmetic, conversion, kernel of a u32 are refused by name, never miscompiled"
bound = true

[[acceptance]]
text = "u32 elsewhere (shared, fixed, units, fn params) stays refused"
bound = true
+++
