+++
id = "01MA31KF67600N7XGRDR9C6W2N"
title = "cuprite E3: pull_rise_time, pull_supply_budget, parallel limits (C50302 follow-ons)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T22:22:43Z"
updated = "2026-12-25T06:43:05Z"
scope = ["crates/cuprite/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "given a cuprite board with open-drain pulls, when the pull supply budget, rise time or sink limit is over or not computable with two pulls or more, then the board is refused C50302 or C51002 and the cuprite tests pass"
bound = true
+++
