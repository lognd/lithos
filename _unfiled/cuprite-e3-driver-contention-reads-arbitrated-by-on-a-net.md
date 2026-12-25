+++
id = "01MA136MJXZBWMVFTN7DKCKETZ"
title = "cuprite: E3 driver_contention reads arbitrated_by on a net"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T04:12:11Z"
updated = "2026-12-25T06:41:55Z"
scope = ["crates/cuprite/cuprite-front/**", "crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "conformance/cuprite/**", "docs/spec/cuprite/7_5_erc_obligations.md", "changelog.d/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "arbitrated_by_contention: two push-pull drivers on a push_pull net are refused as C50301 driver_contention and an arbitrated_by clause on the net accepts them"
bound = true

[[acceptance]]
text = "analog_contention: two drive-model members on an analog net are refused as C50301 driver_contention unless the net states arbitrated_by"
bound = true

[[acceptance]]
text = "arbitrated_by_noted: a net that states arbitrated_by is recorded as unproved in the compile notes, not in skipped"
bound = true

[[acceptance]]
text = "contention_unread: nets with a member whose output enable is not read are named in skipped, never refused"
bound = true
+++
