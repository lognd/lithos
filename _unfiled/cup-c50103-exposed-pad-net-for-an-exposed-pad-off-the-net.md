+++
id = "01MA2GDK7YJ4WP6RF8KNCZZTJC"
title = "cup: C50103 exposed_pad_net for an exposed pad off the net its joins pin names"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T17:22:25Z"
updated = "2026-12-25T06:42:49Z"
scope = ["crates/cuprite/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/CODES.md"]

[[acceptance]]
text = "exposed_pad_net: an exposed_pad whose joins names a pin on another net, rail or ref is refused C50103 at the pad member"
bound = true

[[acceptance]]
text = "five_examples_identical: cup check of the five examples is unchanged"
bound = true
+++
