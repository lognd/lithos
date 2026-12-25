+++
id = "01MA2CES65Y1FEH1A061CSEC4X"
title = "cup: C50103 internal_node_split for a facet join set on two lists"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T16:13:09Z"
updated = "2026-12-25T06:42:40Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "internal_node_split: pins of one facet paths join set that sit on two different nets, rails or refs are refused C50103 at the later pin"
bound = true

[[acceptance]]
text = "five_examples_identical: cup check of the five examples is unchanged"
bound = true
+++
