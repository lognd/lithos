+++
id = "01MA1YE5RTQ9YB6W1587BTVWEG"
title = "R5: +| -| +% -% and their compound assignments on a state"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-17T12:08:09Z"
updated = "2026-12-17T12:19:51Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a +| b and a +% b yield a's type, sat or wrapped; same for - and the compound assignments on a state"
bound = false

[[acceptance]]
text = "a literal left operand, a non-machine-width wrap and a result past 32 bits are refused by name"
bound = false

[[acceptance]]
text = "conformance case, using_qz line, N14-L489"
bound = false
+++
