+++
id = "01MA1ZZPGDYM3THZ44QWK7ZME3"
title = "R5: *| saturating multiply and *|= on a state"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T12:35:12Z"
updated = "2026-12-25T06:42:28Z"
scope = ["crates/quartzite/**", "conformance/lithos/**", "docs/using_qz.md", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "a *| b yields a's type saturated; *|= on a state"
bound = true

[[acceptance]]
text = "result past 32 bits refused by name; *% stays unbuilt (not in the grammar)"
bound = true

[[acceptance]]
text = "conformance case, using_qz line, N14-L490"
bound = true
+++
