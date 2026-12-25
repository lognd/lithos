+++
id = "01MA37SDENV8BRQKQNNVDQ9YHF"
title = "cup: opt-in --deny-unchecked refuses any unchecked item, M00129 (Q7 cup half, N14-L502)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T00:10:49Z"
updated = "2026-12-25T06:43:14Z"
labels = ["creates:conformance/lithos/M00129_unchecked_denied/**"]
scope = ["crates/cuprite/cup/**", "docs/using_qz.md", "docs/using_cup.md", "docs/spec/lithos/10_tools/10_1_lithos_cli.md", "docs/spec/cuprite/**", "changelog.d/**", "conformance/lithos/M00129_unchecked_denied/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "cup check --deny-unchecked exits nonzero with M00129 unchecked_denied when any not-checked item is reported (nextest evidence)"
bound = true
+++
