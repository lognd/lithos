+++
id = "01MAHKZYGR48E1CZ7XV9XTVCVB"
title = "E15 probe side and class: unproved missing_fact, unknown key R10201 (N14-L906)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-23T14:13:28Z"
updated = "2026-12-25T06:48:19Z"
scope = ["crates/cuprite/**", "conformance/cuprite/**", "docs/spec/**", "changelog.d/**"]

[[acceptance]]
text = "A testpoint with no side or class leaves E15 unproved missing_fact <tp>.side or .class unless a complete probe is on the same net; unknown side, class or key is R10201 syntax_unexpected; row N14-L906 and spec text recorded"
bound = true
+++
