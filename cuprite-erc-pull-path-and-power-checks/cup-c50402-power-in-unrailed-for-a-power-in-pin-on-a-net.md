+++
id = "01MA29TP5PCYTWXNWV70D3DFP2"
title = "cup: C50402 power_in_unrailed for a power_in pin on a net"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T15:27:14Z"
updated = "2026-12-25T06:42:36Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "power_in_unrailed: a power_in pin that is a member of a net and of no rail is refused C50402 at the pin"
bound = true

[[acceptance]]
text = "unread_named: a power_in pin on no net, a rail_groups group and nc listing are not read and stay named"
bound = true

[[acceptance]]
text = "five_examples_identical: cup check of the five examples is unchanged"
bound = true
+++
