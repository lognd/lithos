+++
id = "01MA276EQHN1YDFNDP7N0ND59G"
title = "cup: C50401 diode cathodes from facet elements (dual_diode_or, undeclared_feed)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T14:41:13Z"
updated = "2026-12-25T06:42:32Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "dual_diode_or: from d1.k over a diode with two or more elements whose anodes are on rails is refused C50401, from [d1.k] is not"
bound = true

[[acceptance]]
text = "undeclared_feed: a member diode cathode whose anode is on another rail counts as a source; an unnamed one is refused C50401"
bound = true

[[acceptance]]
text = "five_examples_identical: cup check of the five examples is unchanged"
bound = true
+++
