+++
id = "01MAH4GAG9683CHA97AGJH0DGS"
title = "cup --deny-unchecked=own gate (N14-L922)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-23T09:42:48Z"
updated = "2026-12-25T06:48:09Z"
scope = ["crates/cuprite/cup/**", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "docs/spec/DECISIONS.md", "docs/spec/cuprite/**"]

[[acceptance]]
text = "cup check --deny-unchecked=own passes when only join: and v0.5: entries remain and prints the own-gate line; =all refuses tier names; a source locator is not on the not checked line"
bound = true
+++
