+++
id = "01MA37SDENV8BRQKQNNVDQ9YHF"
title = "cup and qz: opt-in --deny-unchecked refuses any unchecked item (Q7, N14-L502)"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-18T00:10:49Z"
updated = "2026-12-18T00:10:49Z"
labels = ["creates:conformance/lithos/M00129_unchecked_denied/**"]
scope = ["crates/cuprite/cup/**", "crates/quartzite/qz/**", "docs/using_qz.md", "docs/using_cup.md", "docs/spec/lithos/10_tools/10_1_lithos_cli.md", "docs/spec/quartzite/**", "docs/spec/cuprite/**", "changelog.d/**", "conformance/lithos/M00129_unchecked_denied/**"]

[[acceptance]]
text = "cup check --deny-unchecked exits nonzero with M00129 unchecked_denied when any not-checked item is reported (nextest evidence)"
bound = false

[[acceptance]]
text = "qz check and qz build --deny-unchecked exit nonzero with M00129 unchecked_denied when claims or unchecked checks are reported; without the flag exits are unchanged"
bound = false
+++
