+++
id = "01MA3RY0RSYJ22JSCJXRM8XHKF"
title = "ERC T1: E12 ground check (C51201 ground_reference)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T05:10:26Z"
updated = "2026-12-25T06:43:47Z"
scope = ["crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "conformance/cuprite/C51201*/**"]

[[acceptance]]
text = "Given a board whose net reaches two ground refs no bond joins, when cup check compiles it, then C51201 ground_reference refuses it once; bonded, rail-only and single-ground boards are accepted and erc:E12 is no longer listed unchecked"
bound = true
+++
