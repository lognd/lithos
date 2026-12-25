+++
id = "01MA1YE5RTQ9YB6W1587BTVWEG"
title = "R5: +| -| +% -% and their compound assignments on a state"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T12:08:09Z"
updated = "2026-12-25T06:42:26Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a +| b and a +% b yield a's type, sat or wrapped; same for - and the compound assignments on a state"
bound = true

[[acceptance]]
text = "a literal left operand, a non-machine-width wrap and a result past 32 bits are refused by name"
bound = true

[[acceptance]]
text = "conformance case, using_qz line, N14-L489"
bound = true
+++
